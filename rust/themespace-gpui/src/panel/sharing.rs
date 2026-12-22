//! Sharing themes with the other apps on this computer.
use std::time::Duration;

use gpui_kit::component::switch::Switch;
use themespace::{Error, hub::Synced};

use super::*;

/// Between looks at the folder.
const LOOK: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct Sharing {
    hub: Option<Hub>,
    open: bool,
    /// The settings as of the last sync, to notice what the app changed itself.
    synced: Option<Settings>,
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
            Ok(Synced { unlinked: false }) => return,
            Ok(Synced { unlinked: true }) => "This app and the linked ones changed theme while \
                apart. It kept its own, and isn't linked anymore."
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
        let (shared, linked) = (settings(cx).is_shared(), settings(cx).is_linked());
        let (others, clashes) = match self.hub() {
            Some(hub) if shared => (hub.others().to_vec(), hub.clashes().to_vec()),
            _ => Default::default(),
        };
        let hint = themespace::hub::summary(settings(cx), &others, &clashes);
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
        if shared {
            let link = Switch::new("themespace-link")
                .checked(linked)
                .accessibility_label("Link this app")
                .on_click(cx.listener(|this, on: &bool, _, cx| match on {
                    true => this.choose_sharing(Hub::link, cx),
                    false => this.choose_sharing(Hub::unlink, cx),
                }));
            let hint = "Change theme together with your other linked apps";
            rows.push(row("Link this app", hint, link, cx));
        }
        for app in others {
            let hint = app.about(linked);
            rows.push(row(app.name, hint, div(), cx));
        }
        card.children(rows)
    }
}
