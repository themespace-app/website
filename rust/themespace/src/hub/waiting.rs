//! Theme changes that wait for someone to accept them in the hub's window. Apps wear
//! them, but nothing saves them.
use std::fs::TryLockError;

use super::*;

/// The pair each group or app would get.
#[derive(Default, Serialize, Deserialize)]
struct List {
    version: u32,
    pairs: BTreeMap<String, Pair>,
}

/// What an app last read of the list.
#[derive(Clone, Debug, Default)]
pub(super) struct Heard {
    stamp: Option<Stamp>,
    pairs: BTreeMap<String, Pair>,
    /// The date, and whether anyone was behind it, at the last glance.
    glance: (Option<Stamp>, bool),
}

impl Pair {
    /// An app's settings, if it kept these.
    pub fn on(&self, settings: &Settings) -> Settings {
        let mut settings = settings.clone();
        settings.wear(self.light.clone(), self.dark.clone());
        settings
    }

    /// One line for an app that wears these while they wait.
    pub fn waits(&self) -> String {
        format!("Trying {} from the hub. It isn't saved yet.", self.name())
    }
}

/// Changes that wait, for as long as this is kept. Then every app goes back to what
/// it wore, even if this program crashed.
#[derive(Debug)]
pub struct Waiting {
    file: PathBuf,
    /// The system lets go of it however this program ends.
    _lock: File,
}

impl Waiting {
    /// Replaces what waits, by the group's ID or the app's program.
    pub fn show(&self, pairs: &BTreeMap<String, Pair>) -> Result<(), Error> {
        let list = List {
            version: VERSION,
            pairs: pairs.clone(),
        };
        let text = serde_json::to_string(&list).expect("plain JSON");
        private_file::write(&self.file, &text)
            .map_err(|_| Error("Couldn't show the change on your apps.".to_owned()))
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.file);
    }
}

impl Hub {
    /// Starts showing changes that wait. Only one program can at a time.
    pub fn wait(&self) -> Result<Waiting, Error> {
        let failed = |_| Error("Couldn't show the change on your apps.".to_owned());
        let lock = self.lock("waiting.lock").map_err(failed)?;
        let lock = lock.ok_or_else(|| {
            Error(
                "Another hub window has changes waiting. Accept or reject those first.".to_owned(),
            )
        })?;
        let waiting = Waiting {
            file: self.waiting_file(),
            _lock: lock,
        };
        // One that crashed left its own.
        waiting.show(&BTreeMap::new())?;
        Ok(waiting)
    }

    /// What this app should wear for now, if a change waits for it or its group. It
    /// isn't the app's to save. Ask as often as you like.
    pub fn waiting(&mut self, settings: &Settings) -> Option<Pair> {
        let seen = settings.seen.as_ref()?;
        let stamp = stamp(&self.waiting_file());
        if stamp != self.waiting.stamp {
            let text = fs::read_to_string(self.waiting_file()).unwrap_or_default();
            let list: List = serde_json::from_str(&text).unwrap_or_default();
            self.waiting.pairs = match list.version {
                VERSION => list.pairs,
                _ => BTreeMap::new(),
            };
            self.waiting.stamp = stamp;
        }
        let item = seen.group.as_ref().unwrap_or(&self.program);
        let pair = self.waiting.pairs.get(item)?;
        self.someone_waits().then(|| pair.clone())
    }

    fn waiting_file(&self) -> PathBuf {
        self.folder.join("waiting.json")
    }

    /// Whether the program that wrote the list still runs.
    fn someone_waits(&self) -> bool {
        let lock = File::open(self.folder.join("waiting.lock"));
        lock.is_ok_and(|lock| matches!(lock.try_lock_shared(), Err(TryLockError::WouldBlock)))
    }

    pub(super) fn glance_waiting(&mut self) -> bool {
        let stamp = stamp(&self.waiting_file());
        let now = (stamp, stamp.is_some() && self.someone_waits());
        std::mem::replace(&mut self.waiting.glance, now) != now
    }
}
