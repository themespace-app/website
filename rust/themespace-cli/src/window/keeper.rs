//! Changes the settings of the apps the hub themes, off to the side: installing an
//! extension takes seconds.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{Receiver, Sender, channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use eframe::egui::Context;
use themespace::{
    Error,
    hub::{Board, Pair},
};

use crate::{
    apps::{APPS, App, panel},
    follow::{self, SETTLING, follow, is_behind, is_kept, is_settling, picked_in},
    picks::Pick,
    system::System,
};

type Want = Option<Pair>;

/// What starts a program.
type Start = fn(&Path) -> io::Result<()>;

struct Job {
    want: Want,
    restart: Option<Start>,
    /// The app put it on itself.
    is_on: bool,
}

struct Done {
    id: &'static str,
    want: Want,
    result: Result<(), Error>,
}

pub struct Keeper {
    system: System,
    /// One each, so a slow app doesn't hold up the others in its group.
    workers: BTreeMap<&'static str, (Sender<Job>, JoinHandle<()>)>,
    say: Sender<Done>,
    done: Receiver<Done>,
    /// What each was last asked to wear.
    asked: BTreeMap<&'static str, Want>,
    /// Those that aren't there yet.
    busy: BTreeSet<&'static str>,
    /// Why one couldn't be changed.
    pub problems: BTreeMap<&'static str, String>,
    /// Those open in an older theme, which only a restart changes, and when that was
    /// looked at.
    behind: BTreeSet<&'static str>,
    looked: Option<Instant>,
    /// What someone picked inside one that wears a theme of the hub's.
    pub picks: BTreeMap<&'static str, Pick>,
    /// Whether to look for those.
    look_inside: Arc<AtomicBool>,
    /// The files that say so.
    files: Arc<Mutex<Vec<PathBuf>>>,
    watches: bool,
    /// What someone picked in ThemeSpace's panel inside one.
    pub panels: BTreeMap<&'static str, Pair>,
    /// The other apps in the group of each, and those its panel names.
    others: BTreeMap<&'static str, Vec<String>>,
    told: BTreeMap<&'static str, Vec<String>>,
}

/// How often it looks whether those files changed, so a theme picked in an app is soon
/// everywhere.
const OFTEN: Duration = Duration::from_millis(500);

pub fn known(program: &str) -> Option<&'static App> {
    APPS.iter().find(|app| app.id == program)
}

impl Keeper {
    pub fn new(system: System) -> Self {
        let (say, done) = channel();
        Self {
            system,
            workers: BTreeMap::new(),
            say,
            done,
            asked: BTreeMap::new(),
            busy: BTreeSet::new(),
            problems: BTreeMap::new(),
            behind: BTreeSet::new(),
            looked: None,
            picks: BTreeMap::new(),
            look_inside: Arc::new(AtomicBool::new(true)),
            files: Arc::default(),
            watches: false,
            panels: BTreeMap::new(),
            others: BTreeMap::new(),
            told: BTreeMap::new(),
        }
    }

    /// Gives back what's no longer on the board since the hub last ran.
    pub fn catch_up(&mut self, system: &System, board: &Board) {
        for app in APPS.iter().filter(|app| is_kept(system, app)) {
            if board.app(app.id).is_none() {
                self.want(app.id, None);
            }
        }
        self.keep_up(&Board::default(), board);
    }

    /// Makes the apps wear what the board says, if that's news.
    pub fn keep_up(&mut self, before: &Board, board: &Board) {
        self.look_inside.store(true, Relaxed);
        for app in board.apps.iter().filter(|app| app.by_hub) {
            if let Some(known) = known(&app.program).filter(|known| known.picks) {
                let group = app.group.iter().flat_map(|group| board.members(group));
                let others = group.filter(|other| other.program != app.program);
                let others = others.map(|other| other.name.clone()).collect();
                self.others.insert(known.id, others);
            }
            self.want(&app.program, app.wears.clone());
        }
        for app in before.apps.iter().filter(|app| app.by_hub) {
            if board.app(&app.program).is_none() {
                self.want(&app.program, None);
            }
        }
    }

    fn want(&mut self, program: &str, want: Want) {
        // From a newer hub, which can.
        let Some(app) = known(program) else {
            return;
        };
        if self.asked.get(app.id) != Some(&want) {
            self.ask(app, want, None);
        }
    }

    pub fn again(&mut self, program: &str) {
        if let Some(app) = known(program)
            && let Some(want) = self.asked.get(app.id).cloned()
        {
            self.ask(app, want, None);
        }
    }

    pub fn restart(&mut self, program: &str, start: Start) {
        if let Some(app) = known(program)
            && let Some(want) = self.asked.get(app.id).cloned()
        {
            self.ask(app, want, Some(start));
        }
    }

    /// Whether an app is open in an older theme, until it's restarted.
    pub fn is_behind(&self, program: &str) -> bool {
        self.behind.contains(program)
    }

    /// Looks for those again, and for picks, now and then. How soon to look again, if there
    /// could be any.
    pub fn look(&mut self) -> Option<Duration> {
        let which = |has: fn(&App) -> bool| -> Vec<_> {
            let worn = self.asked.iter().filter(|(_, wears)| wears.is_some());
            let known = worn.filter_map(|(id, _)| known(id));
            known.filter(|app| has(app)).collect()
        };
        let restarted = which(|app| app.live.needs_restart());
        let picked = which(|app| app.picks);
        let is_time = |at: Option<Instant>, every| at.is_none_or(|at| at.elapsed() >= every);
        let seldom = Duration::from_secs(2);
        if is_time(self.looked, seldom) {
            let behind = restarted.iter().filter(|app| is_behind(&self.system, app));
            self.behind = behind.map(|app| app.id).collect();
            self.looked = Some(Instant::now());
        }
        let mut soon = (!restarted.is_empty()).then_some(seldom);
        if self.look_inside.swap(false, Relaxed) {
            let files = picked.iter().flat_map(|app| picked_in(&self.system, app));
            *self.files.lock().expect("nothing fails there") = files.collect();
            for app in &picked {
                // While it's being changed, its settings are the hub's own doing. It's
                // looked at again after that.
                if self.busy.contains(app.id) {
                    continue;
                }
                self.look_inside(app);
                if is_settling(&self.system, app) {
                    self.look_inside.store(true, Relaxed);
                    soon = Some(SETTLING);
                }
            }
        }
        soon
    }

    /// Wakes the window when someone picks a theme inside an app. Drawing it to look would
    /// cost far more than the look.
    pub fn watch(&mut self, ctx: &Context) {
        if self.watches || self.files.lock().expect("nothing fails there").is_empty() {
            return;
        }
        self.watches = true;
        let (files, news) = (Arc::downgrade(&self.files), self.look_inside.clone());
        let ctx = ctx.clone();
        thread::spawn(move || {
            let written = |path: &PathBuf| fs::metadata(path).and_then(|about| about.modified());
            let mut last = Vec::new();
            while let Some(files) = files.upgrade() {
                let files = files.lock().map(|files| files.clone()).unwrap_or_default();
                let now: Vec<_> = files.iter().map(|path| written(path).ok()).collect();
                if now != last {
                    last = now;
                    news.store(true, Relaxed);
                    ctx.request_repaint();
                }
                thread::sleep(OFTEN);
            }
        });
    }

    fn look_inside(&mut self, app: &'static App) {
        let others = self.others.get(app.id).cloned().unwrap_or_default();
        if self.told.get(app.id) != Some(&others) && is_kept(&self.system, app) {
            // Without it, the panel only says less.
            let _ = panel::tell(&self.system, app, &others);
            self.told.insert(app.id, others);
        }
        if let Some(pair) = follow::picked_in_panel(&self.system, app) {
            self.picks.remove(app.id);
            self.panels.insert(app.id, pair);
            return;
        }
        match follow::picked(&self.system, app) {
            Ok(Some(pick)) => drop(self.picks.insert(app.id, pick)),
            Ok(None) => drop(self.picks.remove(app.id)),
            // Someone may be halfway through a change.
            Err(_) => {}
        }
    }

    #[cfg(test)]
    pub fn look_now(&mut self) {
        self.looked = None;
        self.look_inside.store(true, Relaxed);
    }

    fn ask(&mut self, app: &'static App, want: Want, restart: Option<Start>) {
        self.asked.insert(app.id, want.clone());
        self.busy.insert(app.id);
        self.picks.remove(app.id);
        let on = self.panels.remove(app.id);
        let is_on = on.is_some() && on == want;
        if want.is_none() {
            self.told.remove(app.id);
        }
        let worker = self.workers.entry(app.id).or_insert_with(|| {
            let (jobs, todo) = channel::<Job>();
            let (system, say) = (self.system.clone(), self.say.clone());
            let work = move || {
                while let Ok(mut job) = todo.recv() {
                    // Only the last of several matters, but for a restart.
                    for next in todo.try_iter() {
                        let restart = next.restart.or(job.restart);
                        job = Job { restart, ..next };
                    }
                    let Job {
                        want,
                        restart: start,
                        is_on,
                    } = job;
                    let mut result = match want.as_ref().filter(|_| is_on) {
                        Some(pair) => follow::adopt(&system, app, pair),
                        None => follow(&system, app, want.as_ref()),
                    };
                    if let Some(start) = start.filter(|_| result.is_ok()) {
                        result = follow::restart(&system, app, want.as_ref(), start);
                    }
                    let id = app.id;
                    if say.send(Done { id, want, result }).is_err() {
                        return;
                    }
                }
            };
            (jobs, thread::spawn(work))
        });
        let _ = worker.0.send(Job {
            want,
            restart,
            is_on,
        });
    }

    /// Those that couldn't be changed since the last time.
    pub fn hear(&mut self) -> Vec<(&'static str, Error)> {
        let mut failed = Vec::new();
        for Done { id, want, result } in self.done.try_iter() {
            // It was asked something else meanwhile.
            if self.asked.get(id) != Some(&want) {
                continue;
            }
            self.busy.remove(id);
            self.problems.remove(id);
            self.looked = None;
            self.look_inside.store(true, Relaxed);
            if let Err(error) = result {
                self.problems.insert(id, error.to_string());
                failed.push((id, error));
            }
        }
        failed
    }

    pub fn is_busy(&self) -> bool {
        !self.busy.is_empty()
    }

    pub fn changes(&self, program: &str) -> bool {
        self.busy.contains(program)
    }
}

impl Drop for Keeper {
    /// Finishes what it started, so no app is left half changed.
    fn drop(&mut self) {
        // All are told to stop before any is waited for.
        let workers = std::mem::take(&mut self.workers).into_values();
        let threads: Vec<_> = workers.map(|(_, thread)| thread).collect();
        for thread in threads {
            let _ = thread.join();
        }
        for app in self.told.keys().filter_map(|id| known(id)) {
            let _ = panel::tell(&self.system, app, &[]);
        }
    }
}
