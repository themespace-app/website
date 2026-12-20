//! An app with themes of its own. One catalogue serves the whole program, so this
//! is the only test here.
use egui_kittest::{Harness, kittest::Queryable as _};
use themespace_egui::{
    AppearancePanel, apply,
    themespace::{Appearance::Dark, Catalog, Settings, Theme},
};

#[test]
fn an_app_shows_its_own_themes_and_lets_people_add_theirs() {
    let picked = Catalog::pick(&["nord", "dracula", "matcha"]).unwrap();
    let house = ["Harbor", "Dusk", "Noon"];
    let themes: Vec<Theme> = std::iter::zip(picked.themes(), house)
        .map(|(theme, name)| {
            let mut theme = theme.clone();
            theme.id = name.to_lowercase();
            theme.name = name.to_owned();
            theme
        })
        .collect();
    Catalog::from(themes).install();

    let mut started = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(860.0, 900.0))
        .with_max_steps(10)
        .build_ui_state(
            |ui, (panel, settings): &mut (AppearancePanel, Settings)| {
                if !std::mem::replace(&mut started, true) {
                    apply(ui.ctx(), settings);
                }
                egui::CentralPanel::default().show(ui, |ui| panel.show(ui, settings));
            },
            Default::default(),
        );
    #[cfg(feature = "online")]
    {
        h.state_mut().0.online = false;
    }
    h.run();
    for name in house {
        h.get_by_label(name);
    }
    assert!(h.query_by_label("Comfy").is_none());
    assert!(h.state().1.uses("harbor", Dark));

    // There's nothing more to browse, so adding goes straight to importing.
    h.get_by_label("Add theme").click();
    h.run();
    h.get_by_label("Import a theme");
    assert!(h.query_by_label("Back").is_none());
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label("Import a theme").is_none());

    h.get_by_label("Create theme").click();
    h.run();
    h.get_by_label("Save theme").click();
    h.run();
    h.get_by_label("Saved My theme.");
    h.get_by_label("Remove My theme").click();
    h.run();
    h.get_by_label("Remove theme").click();
    h.run();
    assert!(h.state().1.uses("harbor", Dark), "back to the app's first");
}
