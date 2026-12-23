//! Sharing themes with the other apps on this computer.
use std::time::Duration;

use gpui_kit::component::switch::Switch;
use themespace::{
    Error,
    hub::{Pair, Synced},
};

use super::*;

/// Between looks at the folder.
const LOOK: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct Sharing {
    hub: Option<Hub>,
    open: bool,
    /// The settings as of the last sync, to notice what the app changed itself.
    synced: Option<Settings>,
    /// What the hub's window has on this app before someone accepts it.
    pub waiting: Option<Pair>,
    /// Looks at the folder while this app shares.
    looking: Option<Task<()>>,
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

    /// Takes in what other apps changed, and shares what this app did without the
    /// panel. While it shares, this happens on its own.
    pub(super) fn hear(&mut self, cx: &mut Context<Self>) {
        let now = settings(cx);
        if !now.is_shared() {
            self.sharing.looking = None;
            self.wait_for(None, cx);
            return;
        }
        let changed = self.sharing.synced.as_ref() != Some(now);
        let now = now.clone();
        let Some(hub) = self.hub() else {
            self.sharing.looking = None;
            return;
        };
        if changed || hub.has_news() {
            self.sync(now, Hub::sync, cx);
        }
        // After that, so what's accepted is saved before it stops waiting.
        let now = settings(cx).clone();
        let waiting = self.hub().and_then(|hub| hub.waiting(&now));
        self.wait_for(waiting, cx);
        if self.sharing.looking.is_none() {
            self.sharing.looking = Some(cx.spawn(async |this, cx| {
                loop {
                    cx.background_executor().timer(LOOK).await;
                    if this.update(cx, Self::hear).is_err() {
                        return;
                    }
                }
            }));
        }
    }

    fn wait_for(&mut self, waiting: Option<Pair>, cx: &mut Context<Self>) {
        if self.sharing.waiting == waiting {
            return;
        }
        self.sharing.waiting = waiting;
        // Its own, and then whatever goes over it.
        apply(settings(cx).clone(), cx);
        self.wear(cx);
        cx.notify();
    }

    /// Makes `next` the app's settings, in step with the other apps.
    pub(super) fn sync(
        &mut self,
        mut next: Settings,
        how: impl FnOnce(&mut Hub, &mut Settings) -> Result<Synced, Error>,
        cx: &mut Context<Self>,
    ) {
        if let Some(hub) = self.hub() {
            let (before, done) = (hub.clashes().len(), how(hub, &mut next));
            let more = hub.clashes().len() > before;
            self.sharing.open |= more;
            self.sharing.synced = Some(next.clone());
            self.heard(done);
        }
        if next != *settings(cx) {
            apply(next, cx);
            cx.emit(Changed);
        }
        cx.notify();
    }

    fn heard(&mut self, done: Result<Synced, Error>) {
        let problem = match done {
            Ok(Synced { left_group: false }) => return,
            Ok(Synced { left_group: true }) => "This app and its group changed theme while apart. \
                It kept its own, and left the group."
                .to_owned(),
            Err(error) => error.to_string(),
        };
        self.message = Some(Message::Problem(problem.into()));
    }

    /// Does what someone chose in "Other apps".
    fn choose_sharing(
        &mut self,
        how: impl FnOnce(&mut Hub, &mut Settings) -> Result<Synced, Error>,
        cx: &mut Context<Self>,
    ) {
        self.message = None;
        self.sync(settings(cx).clone(), how, cx);
    }

    pub(super) fn other_apps(&mut self, cx: &mut Context<Self>) -> Div {
        let (shared, grouped) = (settings(cx).is_shared(), settings(cx).is_grouped());
        let (places, clashes) = match self.hub() {
            Some(hub) if shared => (hub.places().to_vec(), hub.clashes().to_vec()),
            _ => Default::default(),
        };
        let hint = match &self.sharing.waiting {
            Some(pair) => pair.waits(),
            None => themespace::hub::summary(settings(cx), &places, &clashes),
        };
        let open = self.sharing.open;
        let header = fold("themespace-other-apps", "Other apps", hint, open, cx).on_click(
            cx.listener(|this, _, _, cx| {
                this.sharing.open = !this.sharing.open;
                cx.notify();
            }),
        );
        let card = card(cx).overflow_hidden().child(header.test_support());
        if !open {
            return card;
        }
        let mut rows = Vec::new();
        for clash in clashes {
            let answer = |label: &'static str, keep, id: String| {
                Button::new(SharedString::from(format!("{label} {id}")))
                    .label(label)
                    .outline()
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.choose_sharing(|hub, s| hub.settle(s, &id, keep), cx);
                    }))
            };
            let answers = h_flex()
                .flex_none()
                .gap_2()
                .child(answer(
                    "Use the other app's",
                    Keep::Theirs,
                    clash.id.clone(),
                ))
                .child(answer("Keep this app's", Keep::Mine, clash.id));
            let hint = "Changed here and in another app. Only one is kept.";
            rows.push(row(clash.name, hint, answers, cx));
        }
        let share = Switch::new("themespace-share")
            .checked(shared)
            .accessibility_label("Share themes")
            .on_click(cx.listener(|this, on: &bool, _, cx| match on {
                true => this.choose_sharing(Hub::share, cx),
                false => {
                    this.choose_sharing(|hub, s| hub.stop(s).map(|()| Synced::default()), cx);
                }
            }));
        let hint = "Use the ones you make or add in all your apps on this computer";
        rows.push(row("Share themes", hint, share, cx));
        for place in places {
            let (name, hint) = (place.name.clone(), place.about(grouped));
            let (text, label) = match (place.joined, place.is_group()) {
                (true, _) => ("Leave group", "Leave group".to_owned()),
                (_, true) => ("Join", format!("Join {name}")),
                (_, false) => ("Group", format!("Group with {name}")),
            };
            let button = (place.joined || !grouped).then(|| {
                // Two apps can have one name.
                Button::new(("themespace-place", rows.len()))
                    .label(text)
                    .accessibility_label(label)
                    .outline()
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| match place.joined {
                        true => this.choose_sharing(Hub::leave, cx),
                        false => this.choose_sharing(|hub, s| hub.join(s, &place), cx),
                    }))
            });
            rows.push(row(name, hint, div().flex_none().children(button), cx));
        }
        card.children(rows)
    }
}
