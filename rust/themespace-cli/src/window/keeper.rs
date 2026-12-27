//! Changes the settings of the apps the hub themes, off to the side: installing an
//! extension takes seconds.
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::mpsc::{Receiver, Sender, channel},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use themespace::{
    Error,
    hub::{Board, Pair},
};

use crate::{
    apps::{APPS, App},
    follow::{self, follow, is_behind, is_kept},
    picks::Pick,
    system::System,
};

type Want = Option<Pair>;

/// What starts a program.
type Start = fn(&Path) -> io::Result<()>;

struct Job {
    want: Want,
    restart: Option<Start>,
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
}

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
        for app in board.apps.iter().filter(|app| app.by_hub) {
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

    /// Looks for those again, and for picks, now and then. Whether there could be any.
    pub fn look(&mut self) -> bool {
        let could = |id: &&&'static str| {
            let wears = self.asked.get(*id).is_some_and(Option::is_some);
            wears && known(id).is_some_and(|app| app.live.needs_restart() || app.picks)
        };
        let all: Vec<_> = self.asked.keys().filter(could).copied().collect();
        let is_soon = |at: Instant| at.elapsed() < Duration::from_secs(2);
        if !self.looked.is_some_and(is_soon) {
            let is_behind = |id: &&str| known(id).is_some_and(|app| is_behind(&self.system, app));
            self.behind = all.iter().copied().filter(is_behind).collect();
            for id in &all {
                // While it's being changed, its settings are the hub's own doing.
                if self.busy.contains(id) {
                    continue;
                }
                match known(id).map(|app| follow::picked(&self.system, app)) {
                    Some(Ok(Some(pick))) => drop(self.picks.insert(id, pick)),
                    Some(Ok(None)) => drop(self.picks.remove(id)),
                    // Someone may be halfway through a change.
                    Some(Err(_)) | None => {}
                }
            }
            self.looked = Some(Instant::now());
        }
        !all.is_empty()
    }

    #[cfg(test)]
    pub fn look_now(&mut self) {
        self.looked = None;
    }

    fn ask(&mut self, app: &'static App, want: Want, restart: Option<Start>) {
        self.asked.insert(app.id, want.clone());
        self.busy.insert(app.id);
        self.picks.remove(app.id);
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
                    } = job;
                    let mut result = follow(&system, app, want.as_ref());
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
        let _ = worker.0.send(Job { want, restart });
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
    }
}
