//! Sharing themes with the other apps on this computer.
use std::{
    sync::{Arc, Weak},
    thread,
    time::Duration,
};

use themespace::{
    Error,
    hub::{Pair, Place, Synced},
};

use super::*;

/// Between looks at the folder.
const LOOK: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, Default)]
pub(super) struct Sharing {
    hub: Option<Hub>,
    open: bool,
    /// The settings as of the last sync, to notice what the app changed itself.
    synced: Option<Settings>,
    /// What the hub's window has on this app before someone accepts it.
    pub waiting: Option<Pair>,
    /// Dropping it stops the thread that wakes the app.
    awake: Option<Arc<()>>,
}

/// What someone did in "Other apps".
enum Did {
    Share(bool),
    Join(Place),
    Leave,
    Settle(String, Keep),
}

/// Wakes the app when another one shares something, even while nobody uses it.
fn watch(mut hub: Hub, ctx: egui::Context) -> Arc<()> {
    let awake = Arc::new(());
    let wanted: Weak<()> = Arc::downgrade(&awake);
    thread::spawn(move || {
        while wanted.strong_count() > 0 {
            if hub.glance() {
                ctx.request_repaint();
            }
            thread::sleep(LOOK);
        }
    });
    awake
}

impl AppearancePanel {
    pub(super) fn offers_sharing(&self) -> bool {
        self.hub.is_some() && self.themes && self.library
    }

    fn hub(&mut self) -> Option<&mut Hub> {
        let folder = self.hub.as_ref()?;
        let name = &self.app_name;
        let hub = &mut self.sharing.hub;
        Some(hub.get_or_insert_with(|| Hub::new(folder, name)))
    }

    /// Takes in what other apps changed.
    pub(super) fn hear(&mut self, ui: &Ui, settings: &mut Settings) {
        self.sharing.waiting = None;
        if !settings.is_shared() {
            self.sharing.awake = None;
            return;
        }
        let Some(hub) = self.hub() else {
            return;
        };
        let news = hub.has_news();
        let hub = hub.clone();
        if self.sharing.awake.is_none() {
            self.sharing.awake = Some(watch(hub, ui.ctx().clone()));
        }
        if news || self.sharing.synced.as_ref() != Some(settings) {
            self.keep_in_step(settings);
        }
        // After that, so what's accepted is saved before it stops waiting.
        self.sharing.waiting = self.hub().and_then(|hub| hub.waiting(settings));
    }

    /// Shares what changed here, and takes in what changed elsewhere.
    pub(super) fn keep_in_step(&mut self, settings: &mut Settings) {
        let Some(hub) = self.hub() else {
            return;
        };
        let (before, done) = (hub.clashes().len(), hub.sync(settings));
        let more = hub.clashes().len() > before;
        self.sharing.open |= more;
        self.sharing.synced = Some(settings.clone());
        self.heard(done);
    }

    fn heard(&mut self, done: Result<Synced, Error>) {
        let problem = match done {
            Ok(Synced { left_group: false }) => return,
            Ok(Synced { left_group: true }) => "This app and its group changed theme while apart. \
                It kept its own, and left the group."
                .to_owned(),
            Err(error) => error.to_string(),
        };
        self.message = Some(Message::Problem(problem));
    }

    pub(super) fn other_apps(&mut self, ui: &mut Ui, settings: &mut Settings, colors: &Colors) {
        let (shared, grouped) = (settings.is_shared(), settings.is_grouped());
        let Some(hub) = self.hub() else {
            return;
        };
        let (places, clashes) = match shared {
            true => (hub.places().to_vec(), hub.clashes().to_vec()),
            false => Default::default(),
        };
        let hint = match &self.sharing.waiting {
            Some(pair) => pair.waits(),
            None => themespace::hub::summary(settings, &places, &clashes),
        };
        let mut did = None;
        fold(ui, "Other apps", &hint, &mut self.sharing.open, |ui| {
            for clash in clashes {
                let hint = "Changed here and in another app. Only one is kept.";
                row(ui, &clash.name, hint, |ui| {
                    if ui.button("Keep this app's").clicked() {
                        did = Some(Did::Settle(clash.id.clone(), Keep::Mine));
                    }
                    if ui.button("Use the other app's").clicked() {
                        did = Some(Did::Settle(clash.id, Keep::Theirs));
                    }
                });
            }
            let mut on = shared;
            let hint = "Use the ones you make or add in all your apps on this computer";
            row(ui, "Share themes", hint, |ui| {
                if look::bare_switch(ui, colors, &mut on, "Share themes").changed() {
                    did = Some(Did::Share(on));
                }
            });
            if !shared {
                return;
            }
            for place in places {
                row(ui, &place.name, &place.about(grouped), |ui| {
                    let (text, name) = match (place.joined, place.is_group()) {
                        (true, _) => ("Leave group", "Leave group".to_owned()),
                        _ if grouped => return,
                        (_, true) => ("Join", format!("Join {}", place.name)),
                        (_, false) => ("Group", format!("Group with {}", place.name)),
                    };
                    let button = ui.button(text);
                    button.widget_info(|| WidgetInfo::labeled(Kind::Button, true, &name));
                    if button.clicked() {
                        did = Some(match place.joined {
                            true => Did::Leave,
                            false => Did::Join(place.clone()),
                        });
                    }
                });
            }
        });
        let Some(hub) = self.hub() else {
            return;
        };
        let done = match did {
            None => return,
            Some(Did::Share(true)) => hub.share(settings),
            Some(Did::Share(false)) => hub.stop(settings).map(|()| Synced::default()),
            Some(Did::Join(place)) => hub.join(settings, &place),
            Some(Did::Leave) => hub.leave(settings),
            Some(Did::Settle(id, keep)) => hub.settle(settings, &id, keep),
        };
        self.sharing.synced = Some(settings.clone());
        self.message = None;
        self.heard(done);
    }
}
