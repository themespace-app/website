//! Changes the settings of the apps the hub themes, off to the side: installing an
//! extension takes seconds.
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::mpsc::{Receiver, Sender, channel},
    thread::{self, JoinHandle},
};

use themespace::{
    Error,
    hub::{Board, Pair},
};

use crate::{
    apps::{APPS, App},
    follow::{follow, is_kept},
    system::System,
};

type Want = Option<Pair>;

type Done = (&'static str, Want, Result<(), Error>);

pub struct Keeper {
    system: System,
    /// One each, so a slow app doesn't hold up the others in its group.
    workers: BTreeMap<&'static str, (Sender<Want>, JoinHandle<()>)>,
    say: Sender<Done>,
    done: Receiver<Done>,
    /// What each was last asked to wear.
    asked: BTreeMap<&'static str, Want>,
    /// Those that aren't there yet.
    busy: BTreeSet<&'static str>,
    /// Why one couldn't be changed.
    pub problems: BTreeMap<&'static str, String>,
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
            self.ask(app, want);
        }
    }

    pub fn again(&mut self, program: &str) {
        if let Some(app) = known(program)
            && let Some(want) = self.asked.get(app.id).cloned()
        {
            self.ask(app, want);
        }
    }

    fn ask(&mut self, app: &'static App, want: Want) {
        self.asked.insert(app.id, want.clone());
        self.busy.insert(app.id);
        let worker = self.workers.entry(app.id).or_insert_with(|| {
            let (jobs, todo) = channel::<Want>();
            let (system, say) = (self.system.clone(), self.say.clone());
            let work = move || {
                while let Ok(first) = todo.recv() {
                    // Only the last of several matters.
                    let want = todo.try_iter().last().unwrap_or(first);
                    let result = follow(&system, app, want.as_ref());
                    if say.send((app.id, want, result)).is_err() {
                        return;
                    }
                }
            };
            (jobs, thread::spawn(work))
        });
        let _ = worker.0.send(want);
    }

    /// Those that couldn't be changed since the last time.
    pub fn hear(&mut self) -> Vec<(&'static str, Error)> {
        let mut failed = Vec::new();
        for (id, want, result) in self.done.try_iter() {
            // It was asked something else meanwhile.
            if self.asked.get(id) != Some(&want) {
                continue;
            }
            self.busy.remove(id);
            self.problems.remove(id);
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
