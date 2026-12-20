//! One catalogue serves the whole program, so this file tests one app's.
use themespace::{
    Appearance::{Dark, Light},
    Catalog, Settings, Tab, Theme,
};

const FILE: &str = r#"{"from": ["KQMX-HTZR"], "themes": [{"code": "KQMXHTZR", "theme": THEME}]}"#;

fn house(id: &str, name: &str) -> Theme {
    let mut theme = Catalog::pick(&["nord"]).unwrap().themes()[0].clone();
    theme.id = id.to_owned();
    theme.name = name.to_owned();
    theme
}

fn ids(list: &[Theme]) -> Vec<&str> {
    list.iter().map(|t| t.id.as_str()).collect()
}

#[test]
fn an_app_offers_only_what_its_developer_chose() {
    let file = FILE.replace("THEME", &house("pulled", "Pulled").to_json());
    Catalog::from(vec![house("house", "House")])
        .with(Catalog::from_json(&file).unwrap())
        .with(Catalog::pick(&["dracula"]).unwrap())
        .main(2)
        .install();

    let mut settings = Settings::default();
    assert_eq!(ids(Theme::all()), ["house", "pulled", "dracula"]);
    assert_eq!(ids(Theme::featured()), ["house", "pulled"]);
    assert_eq!(settings.theme(Dark).id, "house");
    assert_eq!(settings.theme(Light).id, "house");
    assert_eq!(Theme::by_code("KQMX-HTZR").unwrap().id, "pulled");
    assert!(Theme::by_code("SHJLK").is_none());
    assert!(settings.find("comfy").is_none());

    // A theme ThemeSpace ships is as much the person's own here as any other.
    let nord = Catalog::pick(&["nord"]).unwrap().themes()[0].clone();
    let id = settings.add(nord, None);
    assert_eq!(settings.added().len(), 1);
    let list = settings.search(Tab::All, "");
    assert_eq!(list.len(), 4);
    assert_eq!(list[1].id, id, "after the app's first themes");
    settings.remove(&id);
    assert_eq!(settings.theme(Dark).id, "house");
}

#[test]
fn catalogues_are_put_together_in_order() {
    let all = Catalog::default();
    assert_eq!(
        all.themes().len(),
        Catalog::themespace().themes().len() + Catalog::tinted().themes().len()
    );
    let picked = Catalog::pick(&["nord", all.code("dracula").unwrap()]).unwrap();
    assert_eq!(ids(picked.themes()), ["nord", "dracula"]);
    assert_eq!(picked.code("nord"), all.code("nord"));
    // The same theme again counts once; another with its ID keeps both.
    let more = picked.with(Catalog::pick(&["nord"]).unwrap());
    let more = more.with(vec![house("nord", "Not Nord")].into());
    assert_eq!(ids(more.themes()), ["nord", "dracula", "nord-2"]);

    let error = Catalog::pick(&["KQMX-HTZR"]).unwrap_err().to_string();
    assert!(error.contains("themespace catalog"), "{error}");
    let error = Catalog::from_json(r#"[{"schemaVersion": 1}]"#).unwrap_err();
    assert!(error.to_string().starts_with("Theme 1: "), "{error}");
    let one = Catalog::from_json(&house("one", "One").to_json()).unwrap();
    assert_eq!(ids(one.themes()), ["one"]);
}

/// `node cli/dist/themespace.mjs catalog <the fixture> nord dracula` wrote it.
#[test]
fn a_file_from_the_command_is_read() {
    let file = Catalog::from_json(include_str!("fixtures/catalog.json")).unwrap();
    assert_eq!(file, Catalog::pick(&["nord", "dracula"]).unwrap());
}

/// Nobody's app should stop because its only theme is dark.
#[test]
fn a_theme_without_an_appearance_shows_the_one_it_has() {
    let dark = Catalog::default();
    let dark = dark.themes().iter().find(|t| t.palette(Light).is_none());
    assert_eq!(dark.unwrap().nearest(Light), Dark);
    assert_eq!(dark.unwrap().nearest(Dark), Dark);
}
