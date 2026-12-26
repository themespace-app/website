//! The account: signing in, and keeping the themes here and online the same.
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError, channel},
    },
    thread,
    time::{Duration, Instant},
};

use eframe::egui::{
    Context, Frame, Label, Margin, Pos2, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke,
    Ui, WidgetInfo, vec2,
};
use themespace::{
    Added, Error, Pasted, Settings,
    hub::Keep,
    online::{
        Asked, Login, SignIn,
        account::{self, Account as Online, Apart, Known, Saved, Unsaved},
    },
};

use super::{
    Act, Look, Page, Who, Window,
    look::{self, Key, line, write_middle},
};
use crate::system::{self, System};

const EVERY: Duration = Duration::from_secs(5 * 60);
/// So that dragging a slider in an app isn't a save for each step.
const CALM: Duration = Duration::from_secs(2);

/// An answer that's on its way.
struct Coming<T>(Receiver<T>);

impl<T: Send + 'static> Coming<T> {
    fn start(ctx: &Context, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (say, answer) = channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = say.send(work());
            ctx.request_repaint();
        });
        Self(answer)
    }

    fn take(&self) -> Option<T> {
        match self.0.try_recv() {
            Ok(answer) => Some(answer),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => panic!("its thread stopped"),
        }
    }
}

enum Signing {
    Starting(Coming<Result<SignIn, Error>>),
    Showing {
        asked: SignIn,
        answer: Coming<Result<Login, Error>>,
        cancelled: Arc<AtomicBool>,
    },
}

type Saves = (Vec<(Unsaved, Saved)>, Option<Error>);

enum Busy {
    Looking(Coming<Result<Option<Online>, Error>>),
    Saving(usize, Coming<Saves>),
}

/// What someone did on its page.
pub enum Do {
    SignIn,
    Cancel,
    SignOut,
    Check,
    Browse(String),
    Copy(String),
    Settle(String, Keep),
    SaveAgain,
    Export,
    Import,
}

pub struct Account {
    server: String,
    login_file: PathBuf,
    known_file: PathBuf,
    login: Option<Login>,
    signing: Option<Signing>,
    /// Why someone isn't signed in after all.
    stopped: Option<String>,
    known: Known,
    online: Option<Online>,
    busy: Option<Busy>,
    clashes: Vec<Apart>,
    only_here: usize,
    /// Those the account didn't take, and why.
    refused: Vec<(String, String)>,
    problem: Option<String>,
    checked: Option<Instant>,
    next: Instant,
    /// The themes here when they were last looked at.
    here: Vec<Added>,
    exporting: Option<Coming<Option<Result<String, Error>>>>,
    importing: Option<Coming<Option<Result<String, Error>>>>,
    /// Opens a page in the browser.
    pub browse: fn(&str),
}

impl Account {
    pub fn new(system: &System, server: &str) -> Self {
        // Its own: this is the one sign-in that may save.
        let login_file = system.config.join("themespace/apps/themespace-hub.json");
        let known_file = system.state.join("themespace/account.json");
        let known = system::read(&known_file).ok().flatten();
        // Without it, what's the same on both sides is found out again.
        let known = known.and_then(|text| serde_json::from_str(&text).ok());
        Self {
            server: server.to_owned(),
            login: Login::load(&login_file, server),
            login_file,
            known_file,
            signing: None,
            stopped: None,
            known: known.unwrap_or_default(),
            online: None,
            busy: None,
            clashes: Vec::new(),
            only_here: 0,
            refused: Vec::new(),
            problem: None,
            checked: None,
            next: Instant::now(),
            here: Vec::new(),
            exporting: None,
            importing: None,
            browse: crate::open_page,
        }
    }

    /// After the themes here may have changed.
    pub fn heard(&mut self, settings: &Settings) {
        if self.here != settings.added() {
            self.here = settings.added().to_vec();
            self.next = self.next.min(Instant::now() + CALM);
        }
    }

    /// Whether it's done for now.
    #[cfg(test)]
    pub fn is_calm(&self) -> bool {
        self.login.is_none() || self.busy.is_none() && self.next > Instant::now()
    }

    fn needs_a_look(&self) -> bool {
        !self.clashes.is_empty() || !self.refused.is_empty() || self.stopped.is_some()
    }

    fn sign_in(&mut self, ctx: &Context) {
        let server = self.server.clone();
        self.stopped = None;
        let asked = Coming::start(ctx, move || SignIn::for_hub(&server));
        self.signing = Some(Signing::Starting(asked));
    }

    fn cancel(&mut self) {
        if let Some(Signing::Showing { cancelled, .. }) = self.signing.take() {
            cancelled.store(true, Ordering::Relaxed);
        }
    }

    fn wait_for(&self, ctx: &Context, asked: SignIn) -> Signing {
        let cancelled = Arc::new(AtomicBool::new(false));
        let (stop, file, mut again) = (cancelled.clone(), self.login_file.clone(), asked.clone());
        let answer = Coming::start(ctx, move || {
            loop {
                thread::sleep(again.wait());
                if stop.load(Ordering::Relaxed) {
                    return Err(Error(String::new()));
                }
                match again.ask(&file) {
                    Asked::NotYet(next) => again = next,
                    Asked::Approved(login) => {
                        // Approved just as it was cancelled.
                        if stop.load(Ordering::Relaxed) {
                            login.sign_out(&file);
                        }
                        return Ok(login);
                    }
                    Asked::Stopped(_, error) => return Err(error),
                }
            }
        });
        Signing::Showing {
            asked,
            answer,
            cancelled,
        }
    }

    fn sign_out(&mut self) {
        if let Some(login) = self.login.take() {
            let file = self.login_file.clone();
            thread::spawn(move || login.sign_out(&file));
        }
        self.busy = None;
        self.online = None;
        self.clashes.clear();
        self.refused.clear();
        self.only_here = 0;
        self.problem = None;
        self.checked = None;
    }

    fn ended(&mut self) {
        self.sign_out();
        self.stopped = Some("Your ThemeSpace sign-in ended.".to_owned());
    }

    /// Takes in how signing in goes.
    fn follow_signing_in(&mut self, ctx: &Context) {
        self.signing = match self.signing.take() {
            Some(Signing::Starting(answer)) => match answer.take() {
                None => Some(Signing::Starting(answer)),
                Some(Ok(asked)) => {
                    (self.browse)(asked.page());
                    Some(self.wait_for(ctx, asked))
                }
                Some(Err(error)) => {
                    self.stopped = Some(error.to_string());
                    None
                }
            },
            Some(Signing::Showing {
                asked,
                answer,
                cancelled,
            }) => match answer.take() {
                None => Some(Signing::Showing {
                    asked,
                    answer,
                    cancelled,
                }),
                Some(Ok(login)) => {
                    self.login = Some(login);
                    self.next = Instant::now();
                    None
                }
                Some(Err(error)) => {
                    self.stopped = Some(error.to_string());
                    None
                }
            },
            None => None,
        };
    }

    fn remember(&mut self, known: Known) -> Result<(), Error> {
        if self.known != known {
            let text = serde_json::to_string(&known).expect("plain JSON");
            system::write(&self.known_file, &text)?;
            self.known = known;
        }
        Ok(())
    }

    fn save(&mut self, ctx: &Context, unsaved: Vec<Unsaved>) {
        let Some(login) = self.login.clone() else {
            return;
        };
        let count = unsaved.len();
        let saves = Coming::start(ctx, move || {
            let mut done = Vec::new();
            for one in unsaved {
                match account::save(&login, &one) {
                    Ok(saved) => {
                        let ended = saved == Saved::SignInEnded;
                        done.push((one, saved));
                        if ended {
                            break;
                        }
                    }
                    Err(error) => return (done, Some(error)),
                }
            }
            (done, None)
        });
        self.busy = Some(Busy::Saving(count, saves));
    }

    fn took_saves(&mut self, (saves, problem): Saves) {
        self.next = Instant::now() + EVERY;
        self.problem = problem.map(|error| error.to_string());
        let mut known = self.known.clone();
        let mut ended = false;
        for (unsaved, saved) in saves {
            match saved {
                Saved::Yes(revision) => {
                    known.saved(&unsaved, revision);
                    // To count them, and for their codes.
                    self.next = Instant::now();
                }
                Saved::ChangedOnline => self.next = Instant::now(),
                Saved::Refused(why) => {
                    self.refused.push((unsaved.theme.name, why.to_string()));
                }
                Saved::SignInEnded => ended = true,
            }
        }
        if let Err(error) = self.remember(known) {
            self.problem = Some(error.to_string());
        }
        if self.problem.is_some() {
            self.next = Instant::now() + EVERY;
        }
        if ended {
            self.ended();
        }
    }
}

impl Window {
    /// Keeps up with the account. It asks for nothing while nobody is signed in.
    pub(super) fn keep_in_step(&mut self, ctx: &Context) {
        self.account.follow_signing_in(ctx);
        self.finish_files();
        if self.account.login.is_none() {
            return;
        }
        match self.account.busy.take() {
            None if Instant::now() >= self.account.next => {
                let login = self.account.login.clone().expect("someone is signed in");
                let look = Coming::start(ctx, move || account::account(&login));
                self.account.busy = Some(Busy::Looking(look));
            }
            None => {
                let left = self.account.next.duration_since(Instant::now());
                // The page counts the minutes.
                ctx.request_repaint_after(left.min(Duration::from_secs(30)));
            }
            Some(Busy::Looking(answer)) => match answer.take() {
                None => self.account.busy = Some(Busy::Looking(answer)),
                Some(Ok(Some(online))) => {
                    self.account.checked = Some(Instant::now());
                    self.account.online = Some(online);
                    self.meet(ctx);
                }
                Some(Ok(None)) => self.account.ended(),
                Some(Err(error)) => {
                    self.account.problem = Some(error.to_string());
                    self.account.next = Instant::now() + EVERY;
                }
            },
            Some(Busy::Saving(count, answer)) => match answer.take() {
                None => self.account.busy = Some(Busy::Saving(count, answer)),
                Some(saves) => self.account.took_saves(saves),
            },
        }
    }

    /// Changes the themes here, for every app that shares them. When it can't,
    /// nothing is changed.
    fn change_themes<T>(&mut self, change: impl FnOnce(&mut Settings) -> T) -> Option<T> {
        let mut next = self.now.settings.clone();
        let result = change(&mut next);
        if next == self.now.settings {
            return Some(result);
        }
        let before = self.board.clone();
        let done = self.hub.sync(&mut next);
        if !self.took(done) {
            return None;
        }
        self.now.settings = next;
        self.account.here = self.now.settings.added().to_vec();
        self.keep();
        if self.board != before {
            // Going back would bring back a theme as it was.
            self.undo.clear();
            if let Some(toast) = &mut self.toast {
                toast.undo = false;
            }
        }
        // An app may have changed something just before.
        self.list(Who::App, None);
        self.show_waiting();
        Some(result)
    }

    /// Goes through what's online and what's here.
    fn meet(&mut self, ctx: &Context) {
        let Some(online) = self.account.online.clone() else {
            return;
        };
        // What an app changed a moment ago would be lost to what's online.
        self.listen();
        let mut known = self.account.known.clone();
        let before = self.now.settings.added().len();
        self.account.next = Instant::now() + EVERY;
        let Some(met) = self.change_themes(|settings| known.meet(settings, &online)) else {
            self.account.problem = Some("Couldn't change the themes here.".to_owned());
            return;
        };
        let came = self.now.settings.added().len().saturating_sub(before);
        if came > 0 {
            self.say(format!("{} came from your account.", themes(came)), false);
        }
        self.account.problem = self.account.remember(known).err().map(|e| e.to_string());
        self.account.clashes = met.clashes;
        self.account.only_here = met.only_here;
        self.account.refused.clear();
        if !met.unsaved.is_empty() && self.account.problem.is_none() {
            self.account.save(ctx, met.unsaved);
        }
    }

    pub(super) fn do_account(&mut self, ctx: &Context, what: Do) {
        match what {
            Do::SignIn => self.account.sign_in(ctx),
            Do::Cancel => self.account.cancel(),
            Do::Browse(page) => (self.account.browse)(&page),
            Do::Copy(link) => {
                self.copied = Some(link);
                self.say("Copied the sign-in link.", false);
            }
            Do::Check => self.account.next = Instant::now(),
            Do::SignOut => {
                self.account.sign_out();
                self.say("Signed out. Your themes are still here.", false);
            }
            Do::Settle(id, keep) => {
                let Some(online) = self.account.online.clone() else {
                    return;
                };
                let mut known = self.account.known.clone();
                let settle = |settings: &mut Settings| known.settle(settings, &online, &id, keep);
                let Some(unsaved) = self.change_themes(settle) else {
                    return;
                };
                self.account.problem = self.account.remember(known).err().map(|e| e.to_string());
                self.account.clashes.retain(|apart| apart.online.id != id);
                if let Some(unsaved) = unsaved {
                    self.account.save(ctx, vec![unsaved]);
                }
            }
            Do::SaveAgain => {
                if let Some(online) = &self.account.online {
                    let mut known = self.account.known.clone();
                    known.save_again(online);
                    let kept = self.account.remember(known);
                    self.account.problem = kept.err().map(|e| e.to_string());
                    self.account.next = Instant::now();
                }
            }
            Do::Export => {
                let text = self.now.settings.export();
                self.account.exporting = Some(Coming::start(ctx, move || {
                    let dialog = rfd::FileDialog::new().set_file_name("themes.json");
                    let file = dialog.add_filter("Themes", &["json"]).save_file()?;
                    let name = file.file_name().unwrap_or_default().to_string_lossy();
                    Some(system::write(&file, &text).map(|()| name.into_owned()))
                }));
            }
            Do::Import => {
                self.account.importing = Some(Coming::start(ctx, move || {
                    let dialog = rfd::FileDialog::new().add_filter("Themes", &["json"]);
                    let text = system::read(&dialog.pick_file()?);
                    Some(text.map(Option::unwrap_or_default))
                }));
            }
        }
    }

    fn finish_files(&mut self) {
        let take = |slot: &mut Option<Coming<_>>| {
            let answer = slot.as_ref().and_then(Coming::take);
            if answer.is_some() {
                *slot = None;
            }
            answer.flatten()
        };
        match take(&mut self.account.exporting) {
            Some(Ok(name)) => {
                let count = themes(self.now.settings.added().len());
                self.say(format!("Saved your {count} to {name}."), false);
            }
            Some(Err(error)) => self.say(error.to_string(), false),
            None => {}
        }
        match take(&mut self.account.importing) {
            Some(Ok(text)) => self.import(&text),
            Some(Err(error)) => self.say(error.to_string(), false),
            None => {}
        }
    }

    pub(super) fn import(&mut self, text: &str) {
        let text = text.trim_start_matches('\u{feff}').trim_start();
        // Codes and links are for pasting, so a file isn't told how they look.
        if !text.starts_with(['{', '[']) {
            return self.say("That file isn't a theme.", false);
        }
        let found = match Pasted::read(text) {
            Ok(Pasted::Themes(found)) => found,
            Ok(Pasted::Theme(theme)) => vec![Added {
                theme: *theme,
                code: None,
                private: false,
            }],
            Ok(_) => return self.say("That file isn't a theme.", false),
            Err(error) => return self.say(error.to_string(), false),
        };
        let before = self.now.settings.added().len();
        if self.change_themes(|s| s.insert_all(found)).is_none() {
            return;
        }
        // They go to the account as well.
        self.account.next = self.account.next.min(Instant::now() + CALM);
        self.say(
            match self.now.settings.added().len().saturating_sub(before) {
                0 => "You have those already.".to_owned(),
                count => format!("Added {}. Find them in Themes, under Yours.", themes(count)),
            },
            false,
        );
    }

    /// The round picture at the foot of the sidebar.
    pub(super) fn picture(&mut self, ui: &Ui, look: &Look, middle: Pos2) {
        let at = Rect::from_center_size(middle, vec2(44.0, 44.0));
        let response = ui.interact(at, ui.scope_id().with("account"), Sense::click());
        let here = self.page == Page::Account;
        let who = self.account.login.as_ref();
        let hint = match who.map(Login::name) {
            Some(Some(name)) => format!("Your account, {name}"),
            Some(None) => "Your account".to_owned(),
            None => "Your account. You aren't signed in".to_owned(),
        };
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, here, "Account"));
        let painter = ui.painter();
        if here || response.hovered() {
            let ring = if here { look.ink } else { look.line };
            painter.circle_stroke(middle, 20.0, Stroke::new(2.0, ring));
        }
        portrait(ui, middle, 16.0, who, look);
        if self.account.needs_a_look() {
            look::flag(ui, painter, middle + vec2(14.0, -12.0), look);
        }
        if response.has_focus() {
            look::focus(painter, at, look);
        }
        if response.on_hover_text(hint).clicked() {
            self.page = Page::Account;
        }
    }

    pub(super) fn account(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        let mut act = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin::symmetric(24, 18))
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(660.0));
                    ui.spacing_mut().item_spacing.y = 4.0;
                    act = match self.account.login.clone() {
                        Some(login) => self.signed_in(ui, &login, look),
                        None => self.signed_out(ui, look),
                    };
                    act = act.take().or(self.files(ui, look));
                    // So a note over the end can be scrolled clear of it.
                    ui.add_space(70.0 + self.changes.height);
                });
        });
        act.map(Act::Account)
    }

    fn signed_out(&self, ui: &mut Ui, look: &Look) -> Option<Do> {
        head(
            ui,
            None,
            "You're not signed in",
            "The hub works without an account. Your themes stay on this computer.",
            look,
        );
        let mut did = None;
        ui.add_space(12.0);
        card(ui, look, |ui| match &self.account.signing {
            None => {
                if let Some(why) = &self.account.stopped {
                    titled(ui, why, true, look);
                    ui.add_space(6.0);
                }
                words(ui, "Signing in", 15.0, true, look.ink);
                for text in [
                    "Brings the themes in your account to this computer, and to every app that shares its themes with the hub.",
                    "Saves the themes from those apps to your account. Only you can see them, until you publish one on ThemeSpace.",
                    "Never deletes a theme, here or online.",
                ] {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        words(ui, "•", 14.0, true, look.ink);
                        words(ui, text, 14.0, false, look.ink);
                    });
                }
                ui.add_space(8.0);
                if press(ui, "Sign in with your browser", Key::Accent, look, true).clicked() {
                    did = Some(Do::SignIn);
                }
            }
            Some(Signing::Starting(_)) => {
                words(ui, "Getting a code from ThemeSpace…", 14.0, false, look.ink);
                ui.add_space(8.0);
                if press(ui, "Cancel", Key::Plain, look, true).clicked() {
                    did = Some(Do::Cancel);
                }
            }
            Some(Signing::Showing { asked, .. }) => {
                words(
                    ui,
                    "Approve this code in your browser",
                    15.0,
                    true,
                    look.ink,
                );
                let code = RichText::new(asked.code()).monospace().size(30.0);
                ui.add(Label::new(code.color(look.ink)).selectable(true));
                let text = "Check that the page shows the same code. The hub signs in once you approve it.";
                words(ui, text, 14.0, false, look.ink);
                let text = format!("If no page opened, go to {}", asked.address());
                words(ui, &text, 13.0, false, look.quiet);
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    if press(ui, "Open the page again", Key::Accent, look, true).clicked() {
                        did = Some(Do::Browse(asked.page().to_owned()));
                    }
                    if press(ui, "Copy link", Key::Plain, look, true).clicked() {
                        did = Some(Do::Copy(asked.page().to_owned()));
                    }
                    if press(ui, "Cancel", Key::Plain, look, true).clicked() {
                        did = Some(Do::Cancel);
                    }
                });
            }
        });
        did
    }

    fn signed_in(&self, ui: &mut Ui, login: &Login, look: &Look) -> Option<Do> {
        let account = &self.account;
        let mut did = None;
        head(
            ui,
            Some(login),
            login.name().unwrap_or("Your account"),
            "Signed in to ThemeSpace",
            look,
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            if press(ui, "Your account online", Key::Plain, look, false)
                .on_hover_text("Your page, and everywhere you're signed in")
                .clicked()
            {
                let page = format!("{}/account", account.server.trim_end_matches('/'));
                did = Some(Do::Browse(page));
            }
            if press(ui, "Sign out", Key::Plain, look, false).clicked() {
                did = Some(Do::SignOut);
            }
        });
        heading(ui, "Your themes online", look);
        let count = account.online.as_ref().map_or(0, Online::count);
        let (title, about) = match (&account.busy, &account.problem) {
            (Some(Busy::Saving(count, _)), _) => {
                (format!("Saving {}…", themes(*count)), String::new())
            }
            (Some(_), _) if account.checked.is_none() => ("Checking…".to_owned(), String::new()),
            (_, Some(problem)) => ("Couldn't sync your themes".to_owned(), problem.clone()),
            _ => {
                let title = match account.clashes.len() + account.refused.len() {
                    0 => "Up to date".to_owned(),
                    1 => "1 theme needs a look".to_owned(),
                    n => format!("{n} themes need a look"),
                };
                let when = account.checked.map_or(String::new(), ago);
                let about = format!("{} in your account. {when}", themes(count));
                (title, about)
            }
        };
        let check = match account.problem {
            Some(_) => "Try again",
            None => "Check now",
        };
        let keys = [(check, check.to_owned(), Do::Check)];
        let keys = Vec::from(keys)
            .into_iter()
            .filter(|_| account.busy.is_none());
        did = did.or(item(
            ui,
            look,
            account.problem.is_some(),
            &title,
            &about,
            keys,
        ));
        for apart in &account.clashes {
            did = did.or(choice(ui, look, apart, account.busy.is_some()));
        }
        for (name, why) in &account.refused {
            let title = format!("{name} couldn't be saved");
            did = did.or(item(ui, look, true, &title, why, []));
        }
        if account.only_here > 0 {
            let (are, them) = match account.only_here {
                1 => ("is", "It was"),
                _ => ("are", "They were"),
            };
            let title = format!("{} {are} only here", themes(account.only_here));
            let about = format!("{them} deleted from your account.");
            let save = "Save to your account";
            let keys = [(save, save.to_owned(), Do::SaveAgain)];
            let keys = Vec::from(keys)
                .into_iter()
                .filter(|_| account.busy.is_none());
            did = did.or(item(ui, look, false, &title, &about, keys));
        }
        did
    }

    fn files(&self, ui: &mut Ui, look: &Look) -> Option<Do> {
        heading(ui, "Your themes as files", look);
        let count = self.now.settings.added().len();
        let about = match count {
            0 => "Themes you make or add in an app can be saved to a file here.".to_owned(),
            _ => format!("Saves the {} you made or added to one file.", themes(count)),
        };
        let keys = [("Export…", "Export your themes".to_owned(), Do::Export)];
        let keys = Vec::from(keys).into_iter().filter(|_| count > 0);
        let did = item(ui, look, false, "Export your themes", &about, keys);
        let keys = [("Import…", "Import themes".to_owned(), Do::Import)];
        let about = "Adds the themes in a ThemeSpace file.";
        did.or(item(ui, look, false, "Import themes", about, keys))
    }
}

/// "1 theme", "3 themes".
fn themes(count: usize) -> String {
    match count {
        1 => "1 theme".to_owned(),
        n => format!("{n} themes"),
    }
}

fn ago(when: Instant) -> String {
    match when.elapsed().as_secs() / 60 {
        0 => "Checked just now.".to_owned(),
        1 => "Checked a minute ago.".to_owned(),
        n => format!("Checked {n} minutes ago."),
    }
}

/// The account's first letter, or a person.
fn portrait(ui: &Ui, middle: Pos2, radius: f32, login: Option<&Login>, look: &Look) {
    let painter = ui.painter();
    let first = login.and_then(Login::name).and_then(|n| n.chars().next());
    let (fill, ink) = match login {
        Some(_) => (look.accent, look.on_accent),
        None => (look.plate, look.ink),
    };
    painter.circle_filled(middle, radius, fill);
    match first {
        Some(first) => {
            let first = first.to_uppercase().to_string();
            let first = line(ui, &first, radius * 1.05, true, ink, radius * 2.0);
            write_middle(painter, middle, first);
        }
        None => look::person(painter, middle, radius, ink),
    }
}

fn words(ui: &mut Ui, text: &str, size: f32, bold: bool, color: eframe::egui::Color32) {
    let text = RichText::new(text).size(size).color(color);
    let text = text.variation(b"wght", if bold { 650.0 } else { 450.0 });
    ui.add(Label::new(text).wrap());
}

fn heading(ui: &mut Ui, text: &str, look: &Look) {
    ui.add_space(20.0);
    words(ui, text, 15.0, true, look.ink);
    ui.add_space(4.0);
}

fn head(ui: &mut Ui, login: Option<&Login>, title: &str, about: &str, look: &Look) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        let at = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::hover()).0;
        portrait(ui, at.center(), 28.0, login, look);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(5.0);
            words(ui, title, 22.0, true, look.ink);
            words(ui, about, 14.0, false, look.quiet);
        });
    });
    ui.add_space(6.0);
}

fn card(ui: &mut Ui, look: &Look, content: impl FnOnce(&mut Ui)) {
    let shadow = eframe::egui::Shadow {
        offset: [0, 3],
        blur: 0,
        spread: 0,
        color: look.side,
    };
    let frame = Frame::new().fill(look.plate).corner_radius(12);
    frame.shadow(shadow).inner_margin(16.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui);
    });
    ui.add_space(8.0);
}

/// One thing with what can be done about it. Which was chosen.
fn item(
    ui: &mut Ui,
    look: &Look,
    attention: bool,
    title: &str,
    about: &str,
    keys: impl IntoIterator<Item = (&'static str, String, Do)>,
) -> Option<Do> {
    let keys: Vec<_> = keys.into_iter().collect();
    let wide: f32 = keys
        .iter()
        .map(|(text, ..)| look::key_width(ui, text) + 8.0)
        .sum();
    let mut did = None;
    card(ui, look, |ui| {
        let say = |ui: &mut Ui| {
            titled(ui, title, attention, look);
            if !about.is_empty() {
                words(ui, about, 13.0, false, look.quiet);
            }
        };
        let mut offer = |ui: &mut Ui, (text, name, does): (&str, String, Do)| {
            let size = vec2(look::key_width(ui, text), 31.0);
            let at = ui.allocate_exact_size(size, Sense::hover()).0;
            if on_card(ui, at, text, &name, Key::Plain, look).clicked() {
                did = Some(does);
            }
        };
        let room = ui.available_width();
        if keys.is_empty() {
            say(ui);
        } else if wide < room * 0.55 && room - wide > 200.0 {
            let words_width = room - wide;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.vertical(|ui| {
                    ui.set_width(words_width);
                    say(ui);
                });
                for key in keys {
                    offer(ui, key);
                }
            });
        } else {
            say(ui);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for key in keys {
                    offer(ui, key);
                }
            });
        }
    });
    did
}

/// What's on a card, with a mark when it needs someone.
fn titled(ui: &mut Ui, title: &str, attention: bool, look: &Look) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if attention {
            let at = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover()).0;
            look::flag(ui, ui.painter(), at.center(), look);
        }
        words(ui, title, 14.5, true, look.ink);
    });
}

/// Both sides of one that differs, to keep one of them.
fn choice(ui: &mut Ui, look: &Look, apart: &Apart, busy: bool) -> Option<Do> {
    let mut did = None;
    let name = &apart.here.name;
    card(ui, look, |ui| {
        let title = format!("{name} is different here and online");
        titled(ui, &title, true, look);
        let about = "Keep one of them. It replaces the other, in your apps and your account.";
        words(ui, about, 13.0, false, look.quiet);
        for (side, theme, keep) in [
            ("here", &apart.here, Keep::Mine),
            ("online", &apart.online, Keep::Theirs),
        ] {
            ui.add_space(8.0);
            let size = vec2(ui.available_width(), 44.0);
            let row = ui.allocate_exact_size(size, Sense::hover()).0;
            let tile = Rect::from_min_size(row.min, vec2(64.0, 44.0));
            look::tile(ui.painter(), tile, theme, theme);
            let text = format!("Keep the one {side}");
            let width = look::key_width(ui, &text).min(row.width() - 64.0 - 12.0);
            let key =
                Rect::from_min_size(row.right_center() - vec2(width, 15.5), vec2(width, 31.0));
            let room = key.left() - tile.right() - 22.0;
            if room > 60.0 {
                let shown = look::line(ui, &theme.name, 13.5, false, look.ink, room);
                look::write(ui.painter(), tile.right_center() + vec2(12.0, 0.0), shown);
            }
            if busy {
                continue;
            }
            let name = format!("Keep the {name} {side}");
            if on_card(ui, key, &text, &name, Key::Plain, look).clicked() {
                did = Some(Do::Settle(apart.online.id.clone(), keep));
            }
        }
    });
    did
}

/// On a card, a button is the color of the board.
fn on_card(ui: &Ui, at: Rect, text: &str, name: &str, kind: Key, look: &Look) -> Response {
    let look = &Look {
        plate: look.board,
        ..*look
    };
    look::key(ui, at, text, name, kind, look)
}

fn press(ui: &mut Ui, text: &str, kind: Key, look: &Look, carded: bool) -> Response {
    let size = vec2(look::key_width(ui, text), 34.0);
    let at = ui.allocate_exact_size(size, Sense::hover()).0;
    match carded {
        true => on_card(ui, at, text, text, kind, look),
        false => look::key(ui, at, text, text, kind, look),
    }
}
