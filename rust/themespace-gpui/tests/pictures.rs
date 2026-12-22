//! Draws the panel without opening a window, to look at.
//! `cargo test --features inspect,online --test pictures -- <folder>`
fn main() {
    #[cfg(target_os = "linux")]
    linux::run();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        cell::Cell,
        io::{BufRead as _, BufReader, Write as _},
        net::TcpListener,
        path::PathBuf,
        rc::Rc,
        sync::Arc,
        thread,
        time::Duration,
    };

    use gpui_kit::{
        AnyWindowHandle, AppContext as _, Bounds, Context, Entity, HeadlessAppContext, IntoElement,
        ParentElement as _, Pixels, Point, Render, Styled as _, Window, WindowBounds,
        WindowOptions,
        component::{ActiveTheme as _, Root},
        div, point, px, size,
        test::{TestQueryExt as _, TestWindowExt as _},
    };
    use themespace_gpui::{
        AppearancePanel, apply,
        themespace::{Appearance, Mode, Settings, Theme, hub::Hub},
    };

    struct Page(Entity<AppearancePanel>);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(20.))
                .bg(cx.theme().background)
                .child(self.0.clone())
        }
    }

    struct Picture {
        cx: HeadlessAppContext,
        window: AnyWindowHandle,
        panel: Entity<AppearancePanel>,
        folder: PathBuf,
    }

    impl Picture {
        fn click(&mut self, label: &str) {
            self.click_at(label, |bounds| bounds.center());
        }
        fn click_beside(&mut self, label: &str, right: Pixels) {
            self.click_at(label, |b| point(b.right() + right, b.center().y));
        }
        fn click_at(&mut self, label: &str, at: impl Fn(Bounds<Pixels>) -> Point<Pixels>) {
            self.cx
                .update_window(self.window, |_, window, cx| {
                    window.render_frame(cx);
                    let at = at(window.find_by_label(label).bounds());
                    window.drag(at, at, cx);
                })
                .unwrap();
        }
        fn click_point(&mut self, at: Point<Pixels>) {
            self.cx
                .update_window(self.window, |_, window, cx| window.drag(at, at, cx))
                .unwrap();
        }
        fn point_at(&mut self, position: Point<Pixels>) {
            let moved = gpui_kit::MouseMoveEvent {
                position,
                ..Default::default()
            };
            self.cx
                .update_window(self.window, |_, window, cx| {
                    window.dispatch_event(gpui_kit::PlatformInput::MouseMove(moved), cx)
                })
                .unwrap();
            self.settle();
        }
        fn bounds(&mut self, label: &str) -> Bounds<Pixels> {
            self.cx
                .update_window(self.window, |_, window, cx| {
                    window.render_frame(cx);
                    window.find_by_label(label).bounds()
                })
                .unwrap()
        }
        fn choose(&mut self, label: &str) {
            self.click(label);
            self.settle();
        }
        fn fill(&mut self, label: &str, text: &str) {
            self.choose(label);
            self.cx
                .update_window(self.window, |_, window, cx| window.input(text, cx))
                .unwrap();
            self.settle();
        }
        fn settle(&mut self) {
            for _ in 0..4 {
                // Animations run on the test clock.
                self.cx.advance_clock(Duration::from_millis(400));
                self.cx.run_until_parked();
                self.cx
                    .update_window(self.window, |_, window, cx| window.render_frame(cx))
                    .unwrap();
            }
        }
        /// Sharing with an app called Paint: off, on, and with a theme both changed.
        fn other_apps(&mut self, name: &str) {
            let shared = self.folder.join(format!("hub-{}", std::process::id()));
            let mut paint = Hub::of_program(&shared, "Paint", env!("CARGO_MANIFEST_DIR"));
            let mut theirs = Settings::default();
            let mut rose = Theme::all()
                .iter()
                .find(|t| t.id == "nord")
                .unwrap()
                .clone();
            (rose.id, rose.name) = ("rose".to_owned(), "Rose".to_owned());
            theirs.insert(rose.clone(), None);
            paint.share(&mut theirs).unwrap();
            let folder = shared.clone();
            self.panel.update(&mut self.cx, |panel, cx| {
                panel.hub = Some(folder);
                cx.notify();
            });
            self.choose("Other apps");
            self.save(&format!("{name}-other-apps-off"));
            self.choose("Share themes");
            self.save(&format!("{name}-other-apps"));
            self.choose("Group with Paint");
            self.save(&format!("{name}-other-apps-grouped"));
            rose.description = "theirs".to_owned();
            theirs.insert(rose.clone(), None);
            paint.sync(&mut theirs).unwrap();
            rose.description = "mine".to_owned();
            self.cx.update(|cx| {
                let mut next = themespace_gpui::settings(cx).clone();
                next.insert(rose, None);
                apply(next, cx);
            });
            self.settle();
            self.save(&format!("{name}-other-apps-clash"));
            self.choose("Use the other app's");
            self.choose("Remove Rose");
            self.choose("Remove theme");
            self.choose("Share themes");
            self.choose("Other apps");
            self.panel.update(&mut self.cx, |panel, cx| {
                panel.hub = None;
                cx.notify();
            });
            self.settle();
            std::fs::remove_dir_all(&shared).unwrap();
        }
        fn save(&mut self, name: &str) {
            let path = self.folder.join(format!("gpui-{name}.png"));
            let image = self.cx.capture_screenshot(self.window).expect("a picture");
            image.save(&path).unwrap();
            println!("{}", path.display());
        }
    }

    fn open(cx: HeadlessAppContext, folder: PathBuf, mode: Mode) -> Picture {
        let mut cx = cx;
        let slot = Rc::new(Cell::new(None));
        let opening = cx.update(|cx| {
            let mut settings = Settings::default();
            settings.mode = mode;
            settings.choose("afterglow");
            settings.choose_for("tideline", Appearance::Light);
            let sakura = Theme::all().iter().find(|t| t.id == "sakura");
            let mut mine = sakura.unwrap().clone();
            mine.id = "mine".to_owned();
            mine.name = "My blossom".to_owned();
            settings.insert(mine, None);
            settings.changes.contrast = Some(120.0);
            apply(settings, cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point::default(),
                    size: size(px(760.), px(1180.)),
                })),
                show: false,
                ..Default::default()
            };
            let slot = slot.clone();
            cx.open_window(options, move |window, cx| {
                let panel = cx.new(|cx| {
                    let mut panel = AppearancePanel::new(window, cx);
                    // Nothing here may reach the real ThemeSpace, or this computer's sign-in.
                    panel.server = "http://127.0.0.1:1".to_owned();
                    panel.login_file = None;
                    panel.hub = None;
                    panel
                });
                slot.set(Some(panel.clone()));
                let page = cx.new(|_| Page(panel));
                cx.new(|cx| Root::new(page, window, cx))
            })
        });
        cx.run_until_parked();
        let window = cx.foreground_executor().block_test(opening).unwrap();
        let mut picture = Picture {
            cx,
            window: window.into(),
            panel: slot.take().unwrap(),
            folder,
        };
        picture.settle();
        picture
    }

    /// Answers one request with one published theme.
    fn server() -> String {
        let mut theme = Theme::all()[0].clone();
        theme.id = "shared".to_owned();
        theme.name = "Shared one".to_owned();
        theme.author = "Ada".to_owned();
        let body = format!(
            r#"{{"themes":[{{"code":"BBBBBBBC","theme":{}}}]}}"#,
            theme.to_json()
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            while !lines.next().unwrap().unwrap().is_empty() {}
            write!(
                stream,
                "HTTP/1.1 200 x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        format!("http://{address}")
    }

    /// Knows no codes, and gives out one to approve that nobody does.
    fn refusing_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let here = address.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    reader.read_line(&mut head).unwrap();
                }
                let (status, body) = if head.contains("device/code") {
                    let body = format!(
                        r#"{{"device_code":"d","user_code":"WDJBMJHT","verification_uri_complete":"{here}/device","expires_in":600,"interval":5}}"#
                    );
                    (200, body)
                } else {
                    (404, "{}".to_owned())
                };
                write!(
                    stream,
                    "HTTP/1.1 {status} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        address
    }

    pub fn run() {
        let folder = PathBuf::from(std::env::args().nth(1).expect("a folder"));
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            // None of gpui-kit's icons, as in an app that ships none.
            Arc::new(()),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(gpui_kit::init);
        for (name, mode) in [("dark", Mode::Dark), ("light", Mode::Light)] {
            let mut picture = open(cx, folder.clone(), mode);
            picture.save(name);
            picture.choose("Share My blossom");
            picture.save(&format!("{name}-share"));
            picture.choose("Copy as JSON");
            picture.choose("Remove My blossom");
            picture.save(&format!("{name}-remove"));
            picture.choose("Cancel");
            picture.choose("Export or import themes");
            picture.save(&format!("{name}-account"));
            picture.choose("Export or import themes");
            picture.choose("Interface");
            picture.save(&format!("{name}-interface"));
            picture.choose("Interface");
            picture.other_apps(name);
            picture.choose("Edit My blossom");
            picture.save(&format!("{name}-edit"));
            // The swatch is just right of its code.
            picture.click_beside("Accent code", px(22.));
            picture.settle();
            picture.save(&format!("{name}-color"));
            // Close the picker from outside it, choosing nothing.
            picture.click_beside("Accent code", px(-120.));
            picture.settle();
            picture.choose("Minimize");
            picture.settle();
            picture.save(&format!("{name}-minimized"));
            picture.choose("Open theme editor");
            picture.settle();
            picture.save(&format!("{name}-stretched"));
            // A button's words, the edge of a card, then a heading.
            picture.choose("Inspect");
            let create = picture.bounds("Create theme").center();
            let card = picture.bounds("Matcha").bottom_left();
            for (part, at) in [
                ("words", create),
                ("line", card + point(px(40.), px(0.))),
                ("heading", point(px(24.), px(30.))),
            ] {
                picture.point_at(at);
                picture.save(&format!("{name}-inspect-{part}"));
            }
            picture.click_point(point(px(24.), px(30.)));
            picture.settle();
            picture.save(&format!("{name}-picked"));
            picture.choose("Expand");
            picture.save(&format!("{name}-full"));
            picture.choose("Back to the corner");
            picture.choose("Cancel");
            picture.choose("Add theme");
            picture.save(&format!("{name}-all"));
            picture.choose("Import");
            picture.save(&format!("{name}-import"));
            picture.fill("Theme code or link", "hello");
            picture.choose("Import theme");
            picture.save(&format!("{name}-import-wrong"));
            // Opening it again empties the field.
            picture.choose("Close");
            picture.choose("Add theme");
            picture.choose("Import");
            let code = picture.cx.update(|cx| {
                let code = themespace_gpui::settings(cx).code("nord");
                code.unwrap().to_owned()
            });
            picture.fill("Theme code or link", &code);
            picture.choose("Import theme");
            picture.save(&format!("{name}-found"));
            picture.choose("Try it");
            picture.save(&format!("{name}-trying"));
            picture.choose("Go back");
            picture.choose("Add theme");
            picture.choose("Mine");
            picture.save(&format!("{name}-mine"));
            // Nothing listens there.
            picture.panel.update(&mut picture.cx, |panel, _| {
                panel.server = "http://127.0.0.1:1".to_owned();
            });
            picture.choose("Explore");
            picture.save(&format!("{name}-explore-failed"));
            let address = server();
            picture
                .panel
                .update(&mut picture.cx, |panel, _| panel.server = address);
            // Drawn before the answer is read.
            picture.click("Try again");
            picture.save(&format!("{name}-explore-loading"));
            picture.settle();
            picture.save(&format!("{name}-explore"));
            let address = refusing_server();
            let file = folder.join(format!("login-{}.json", std::process::id()));
            let saved = format!(r#"{{"server":"{address}","token":"old","name":"Ada"}}"#);
            let kept = file.clone();
            picture.panel.update(&mut picture.cx, |panel, _| {
                panel.server = address;
                panel.login_file = Some(kept);
            });
            picture.choose("Close");
            picture.choose("Add theme");
            picture.choose("Import");
            picture.fill("Theme code or link", "kqmx-htzr");
            picture.choose("Import theme");
            picture.save(&format!("{name}-private"));
            picture.choose("Sign in");
            picture.save(&format!("{name}-signing-in"));
            picture.choose("Cancel");
            picture.choose("Close");
            picture.choose("Account");
            picture.save(&format!("{name}-account-offer"));
            picture.choose("Sign in to ThemeSpace");
            picture.save(&format!("{name}-signing-in-panel"));
            picture.choose("Cancel");
            std::fs::write(&file, saved).unwrap();
            // Another app signed in meanwhile.
            picture.panel.update(&mut picture.cx, |panel, cx| {
                panel.login_file = None;
                cx.notify();
            });
            picture.settle();
            let kept = file.clone();
            picture.panel.update(&mut picture.cx, |panel, cx| {
                panel.login_file = Some(kept);
                cx.notify();
            });
            picture.choose("Account");
            picture.save(&format!("{name}-signed-in"));
            picture.choose("Themes in your account");
            picture.save(&format!("{name}-signed-in-mine"));
            std::fs::remove_file(&file).unwrap();
            picture.choose("Close");
            picture.choose("Create theme");
            picture.save(&format!("{name}-create"));
            picture.choose("Cancel");
            cx = picture.cx;
            cx.update_window(picture.window, |_, window, _| window.remove_window())
                .unwrap();
        }
    }
}
