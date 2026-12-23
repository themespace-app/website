//! The theme files of the apps it themes. `web/lib/exporters.ts` owns what's in
//! them; a test compares these to the website's, byte for byte.
use serde::{Serialize, Serializer};
use themespace::{Appearance, Color, Colors, Theme, slugify};

use crate::apps::HUB;

/// The website's generator, which some files name.
pub const GENERATOR: &str = "0.1.0";
pub const PUBLISHER: &str = "themespace-local";
const ANSI: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

#[derive(Debug, PartialEq)]
pub struct File {
    pub path: String,
    pub content: String,
}

/// JSON whose keys stay in the order they're written.
pub enum Json {
    Bool(bool),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Bool(value) => s.serialize_bool(*value),
            Self::Text(text) => s.serialize_str(text),
            Self::List(list) => s.collect_seq(list),
            Self::Map(map) => s.collect_map(map.iter().map(|(k, v)| (k, v))),
        }
    }
}
impl From<bool> for Json {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}
impl From<&str> for Json {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}
impl From<String> for Json {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}
impl From<Color> for Json {
    fn from(color: Color) -> Self {
        Self::Text(color.to_string())
    }
}
impl From<Vec<Json>> for Json {
    fn from(list: Vec<Json>) -> Self {
        Self::List(list)
    }
}

/// `map! { "key": value, … }`, in that order.
macro_rules! map {
    ($($key:literal: $value:expr),* $(,)?) => {
        $crate::files::Json::Map(vec![$(($key.to_owned(), $value.into())),*])
    };
}
pub(crate) use map;

pub fn pretty(json: &Json) -> String {
    serde_json::to_string_pretty(json).expect("plain JSON")
}

pub fn mode_name(mode: Appearance) -> &'static str {
    match mode {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

/// The appearances a theme has, with their colours.
fn modes(theme: &Theme) -> Vec<(Appearance, Colors)> {
    [Appearance::Light, Appearance::Dark]
        .into_iter()
        .filter_map(|mode| Some((mode, theme.colors(mode)?)))
        .collect()
}

fn syntax(c: &Colors) -> [(&'static str, Color); 10] {
    [
        ("keyword", c.syntax_keyword),
        ("string", c.syntax_string),
        ("number", c.syntax_number),
        ("function", c.syntax_function),
        ("type", c.syntax_type),
        ("comment", c.syntax_comment),
        ("variable", c.foreground),
        ("constant", c.syntax_number),
        ("operator", c.accent),
        ("punctuation", c.muted),
    ]
}

pub fn ghostty(theme: &Theme, mode: Appearance, c: &Colors) -> File {
    let palette: Vec<_> = c
        .ansi
        .iter()
        .enumerate()
        .map(|(i, color)| format!("palette = {i}={color}"))
        .collect();
    File {
        path: format!("{}-{}", slugify(&theme.name), mode_name(mode)),
        content: format!(
            "{}\n\nbackground = {}\nforeground = {}\ncursor-color = {}\ncursor-text = {}\nselection-background = {}\nselection-foreground = {}\n",
            palette.join("\n"),
            c.background,
            c.foreground,
            c.accent_fill,
            c.accent_foreground,
            c.selection,
            c.selection_foreground,
        ),
    }
}

pub fn tmux(theme: &Theme, mode: Appearance, c: &Colors) -> File {
    let name = format!("{} {}", theme.name, mode_name(mode));
    let Colors {
        surface,
        foreground,
        muted,
        accent,
        accent_fill,
        accent_foreground,
        border,
        elevated,
        selection,
        selection_foreground,
        success,
        ..
    } = c;
    File {
        path: format!("{}-{}.conf", slugify(&theme.name), mode_name(mode)),
        content: format!(
            r##"# {name} for tmux · Generated with ThemeSpace {GENERATOR}
set -g status-style "bg={surface},fg={foreground}"
set -g window-status-style "bg={surface},fg={muted}"
set -g window-status-current-style "bg={accent_fill},fg={accent_foreground},bold"
set -g pane-border-style "fg={border}"
set -g pane-active-border-style "fg={accent}"
set -g message-style "bg={elevated},fg={foreground}"
set -g message-command-style "bg={selection},fg={selection_foreground}"
set -g mode-style "bg={selection},fg={selection_foreground}"
set -g status-left "#[bg={accent_fill},fg={accent_foreground},bold] #S #[bg={surface},fg={foreground}] "
set -g status-right "#[fg={muted}]%H:%M #[fg={success}]● #[fg={foreground}]#h "
"##
        ),
    }
}

pub fn bat(theme: &Theme, mode: Appearance, c: &Colors) -> File {
    let name = format!("{} {}", theme.name, mode_name(mode))
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let rules: Vec<_> = [
        ("Comment", "comment", c.syntax_comment),
        ("Keyword", "keyword, storage.type", c.syntax_keyword),
        ("String", "string", c.syntax_string),
        ("Number", "constant.numeric", c.syntax_number),
        ("Function", "entity.name.function", c.syntax_function),
        ("Type", "entity.name.type, support.type", c.syntax_type),
        ("Diff Inserted", "markup.inserted", c.success),
        ("Diff Deleted", "markup.deleted", c.error),
        ("Diff Changed", "markup.changed", c.warning),
    ]
    .iter()
    .map(|(label, scope, color)| {
        format!(
            "    <dict>
      <key>name</key><string>{label}</string>
      <key>scope</key><string>{scope}</string>
      <key>settings</key><dict><key>foreground</key><string>{color}</string></dict>
    </dict>"
        )
    })
    .collect();
    File {
        path: format!("{}-{}.tmTheme", slugify(&theme.name), mode_name(mode)),
        content: format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>name</key><string>{name}</string>
  <key>settings</key>
  <array>
    <dict>
      <key>settings</key>
      <dict>
        <key>background</key><string>{}</string>
        <key>foreground</key><string>{}</string>
        <key>caret</key><string>{}</string>
        <key>lineHighlight</key><string>{}</string>
        <key>selection</key><string>{}</string>
        <key>gutter</key><string>{}</string>
        <key>gutterForeground</key><string>{}</string>
      </dict>
    </dict>
{}
  </array>
</dict>
</plist>
"#,
            c.background,
            c.foreground,
            c.accent,
            c.hover,
            c.selection,
            c.surface,
            c.muted,
            rules.join("\n"),
        ),
    }
}

/// One file with every appearance.
pub fn zed(theme: &Theme) -> File {
    let themes = modes(theme)
        .into_iter()
        .map(|(mode, c)| zed_theme(theme, mode, &c));
    let family = map! {
        "$schema": "https://zed.dev/schema/themes/v0.2.0.json",
        "name": theme.name.as_str(),
        "author": theme.author.as_str(),
        "themes": themes.collect::<Vec<_>>(),
    };
    File {
        path: format!("{}.json", slugify(&theme.name)),
        content: pretty(&family) + "\n",
    }
}

fn zed_theme(theme: &Theme, mode: Appearance, c: &Colors) -> Json {
    let mut style: Vec<(String, Json)> = [
        ("background", c.background),
        ("surface.background", c.surface),
        ("elevated_surface.background", c.elevated),
        ("border", c.border),
        ("border.focused", c.focus),
        ("text", c.foreground),
        ("text.muted", c.muted),
        ("text.accent", c.accent),
        ("icon.accent", c.accent),
        ("editor.background", c.background),
        ("editor.foreground", c.foreground),
        ("editor.gutter.background", c.background),
        ("editor.line_number", c.muted),
        ("editor.active_line_number", c.foreground),
        ("editor.active_line.background", c.hover),
        ("toolbar.background", c.surface),
        ("title_bar.background", c.surface),
        ("status_bar.background", c.surface),
        ("tab_bar.background", c.surface),
        ("tab.active_background", c.background),
        ("tab.inactive_background", c.surface),
        ("panel.background", c.surface),
        ("element.background", c.elevated),
        ("element.hover", c.hover),
        ("element.selected", c.selection),
        ("terminal.background", c.background),
        ("terminal.foreground", c.foreground),
    ]
    .map(|(key, color)| (key.to_owned(), color.into()))
    .into();
    style.extend(c.ansi.iter().enumerate().map(|(i, color)| {
        let bright = if i >= 8 { "bright_" } else { "" };
        (
            format!("terminal.ansi.{bright}{}", ANSI[i % 8]),
            (*color).into(),
        )
    }));
    style.extend(
        [
            ("created", c.success),
            ("modified", c.warning),
            ("deleted", c.error),
            ("error", c.error),
            ("warning", c.warning),
            ("info", c.info),
        ]
        .map(|(key, color)| (key.to_owned(), color.into())),
    );
    let player = map! {
        "cursor": c.accent,
        "background": c.accent,
        "selection": c.selection,
    };
    style.push(("players".to_owned(), vec![player].into()));
    let syntax = syntax(c).map(|(key, color)| (key.to_owned(), map! { "color": color }));
    style.push(("syntax".to_owned(), Json::Map(syntax.into())));
    map! {
        "name": format!("{} {}", theme.name, mode_name(mode)),
        "appearance": mode_name(mode),
        "style": Json::Map(style),
    }
}

/// VS Code's extension: its manifest, and the themes it holds.
pub struct Extension {
    pub publisher: &'static str,
    pub name: String,
    pub version: &'static str,
    pub manifest: Json,
    pub themes: Vec<File>,
}

pub fn vscode(theme: &Theme) -> Extension {
    let slug = slugify(&theme.name);
    let modes = modes(theme);
    let (publisher, version) = (PUBLISHER, GENERATOR);
    let listed = modes.iter().map(|(mode, _)| {
        let mode_name = mode_name(*mode);
        let mut listed = vec![
            (
                "label".to_owned(),
                format!("{} {mode_name}", theme.name).into(),
            ),
            (
                "uiTheme".to_owned(),
                if *mode == Appearance::Dark {
                    "vs-dark"
                } else {
                    "vs"
                }
                .into(),
            ),
            (
                "path".to_owned(),
                format!("./themes/{slug}-{mode_name}.json").into(),
            ),
        ];
        // Reads it again when it changes.
        if theme.name == HUB {
            listed.push(("_watch".to_owned(), true.into()));
        }
        Json::Map(listed)
    });
    let manifest = map! {
        "name": slug.as_str(),
        "displayName": theme.name.as_str(),
        "description": theme.description.as_str(),
        "version": version,
        "publisher": publisher,
        "engines": map! { "vscode": "^1.90.0" },
        "categories": vec![Json::from("Themes")],
        "contributes": map! { "themes": listed.collect::<Vec<_>>() },
    };
    let themes = modes.iter().map(|(mode, c)| {
        let mode = mode_name(*mode);
        let json = map! {
            "$schema": "vscode://schemas/color-theme",
            "name": format!("{} {mode}", theme.name),
            "type": mode,
            "colors": vscode_colors(c),
            "semanticHighlighting": true,
            "semanticTokenColors": Json::Map(
                syntax(c).map(|(key, color)| (key.to_owned(), color.into())).into(),
            ),
            "tokenColors": syntax(c).map(|(key, color)| map! {
                "scope": scope(key),
                "settings": map! { "foreground": color },
            }).into_iter().collect::<Vec<_>>(),
        };
        File {
            path: format!("themes/{slug}-{mode}.json"),
            content: pretty(&json) + "\n",
        }
    });
    Extension {
        themes: themes.collect(),
        name: slug,
        publisher,
        version,
        manifest,
    }
}

fn scope(key: &str) -> &str {
    match key {
        "keyword" => "keyword, storage.type, storage.modifier",
        "function" => "entity.name.function, support.function",
        "type" => "entity.name.type, entity.name.class, support.type",
        "number" => "constant.numeric",
        "constant" => "constant.language, constant.other",
        "operator" => "keyword.operator",
        other => other,
    }
}

fn vscode_colors(c: &Colors) -> Json {
    let groups: [(Color, &[&str]); 16] = [
        (
            c.background,
            &[
                "editor.background",
                "editorGutter.background",
                "sideBarSectionHeader.background",
                "panel.background",
                "peekViewEditor.background",
                "tab.activeBackground",
            ],
        ),
        (
            c.surface,
            &[
                "sideBar.background",
                "activityBar.background",
                "titleBar.activeBackground",
                "titleBar.inactiveBackground",
                "statusBar.background",
                "statusBar.noFolderBackground",
                "tab.inactiveBackground",
                "editorGroupHeader.tabsBackground",
            ],
        ),
        (
            c.elevated,
            &[
                "editorWidget.background",
                "dropdown.background",
                "menu.background",
                "quickInput.background",
                "notificationCenterHeader.background",
                "notifications.background",
            ],
        ),
        (
            c.foreground,
            &[
                "foreground",
                "editor.foreground",
                "sideBar.foreground",
                "activityBar.foreground",
                "titleBar.activeForeground",
                "statusBar.foreground",
                "tab.activeForeground",
                "input.foreground",
                "dropdown.foreground",
                "menu.foreground",
                "notifications.foreground",
            ],
        ),
        (
            c.muted,
            &[
                "descriptionForeground",
                "editorLineNumber.foreground",
                "tab.inactiveForeground",
                "input.placeholderForeground",
            ],
        ),
        (
            c.accent,
            &[
                "focusBorder",
                "textLink.foreground",
                "progressBar.background",
                "editorCursor.foreground",
                "editorLink.activeForeground",
            ],
        ),
        (
            c.accent_fill,
            &["button.background", "activityBarBadge.background"],
        ),
        (
            c.accent_foreground,
            &["button.foreground", "activityBarBadge.foreground"],
        ),
        (c.input, &["input.background"]),
        (
            c.border,
            &[
                "editorGroup.border",
                "panel.border",
                "sideBar.border",
                "input.border",
                "dropdown.border",
                "widget.border",
                "menu.border",
                "editorIndentGuide.background1",
            ],
        ),
        (
            c.selection,
            &[
                "editor.selectionBackground",
                "list.activeSelectionBackground",
                "list.inactiveSelectionBackground",
            ],
        ),
        (c.selection_foreground, &["list.activeSelectionForeground"]),
        (
            c.hover,
            &[
                "list.hoverBackground",
                "toolbar.hoverBackground",
                "editor.lineHighlightBackground",
            ],
        ),
        (
            c.success,
            &[
                "gitDecoration.addedResourceForeground",
                "gitDecoration.untrackedResourceForeground",
                "editorGutter.addedBackground",
            ],
        ),
        (
            c.error,
            &[
                "errorForeground",
                "editorError.foreground",
                "gitDecoration.deletedResourceForeground",
                "editorGutter.deletedBackground",
            ],
        ),
        (
            c.warning,
            &[
                "editorWarning.foreground",
                "gitDecoration.modifiedResourceForeground",
                "editorGutter.modifiedBackground",
            ],
        ),
    ];
    let mut out: Vec<(String, Json)> = Vec::new();
    for (color, keys) in groups {
        out.extend(keys.iter().map(|key| ((*key).to_owned(), color.into())));
    }
    let mut add = |key: &str, value: Json| out.push((key.to_owned(), value));
    add("editorLineNumber.activeForeground", c.foreground.into());
    add("editorBracketHighlight.foreground1", c.accent.into());
    add("editorBracketHighlight.foreground2", c.chart2.into());
    add("editorBracketHighlight.foreground3", c.chart3.into());
    let faint = |color: Color| format!("{color}25").into();
    add("diffEditor.insertedTextBackground", faint(c.success));
    add("diffEditor.removedTextBackground", faint(c.error));
    for (i, color) in c.ansi.iter().enumerate() {
        let bright = if i >= 8 { "Bright" } else { "" };
        let (first, rest) = ANSI[i % 8].split_at(1);
        let name = first.to_uppercase() + rest;
        add(&format!("terminal.ansi{bright}{name}"), (*color).into());
    }
    add("terminal.background", c.background.into());
    add("terminal.foreground", c.foreground.into());
    Json::Map(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_the_websites() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../tests/fixtures/files.json")).unwrap();
        assert!(cases.len() > 3);
        for case in cases {
            let theme: Theme = serde_json::from_value(case["theme"].clone()).unwrap();
            let extension = vscode(&theme);
            let mut ours = vec![
                File {
                    path: "package.json".to_owned(),
                    content: pretty(&extension.manifest) + "\n",
                },
                zed(&theme),
            ];
            ours.extend(extension.themes);
            for (mode, c) in modes(&theme) {
                ours.push(ghostty(&theme, mode, &c));
                ours.push(bat(&theme, mode, &c));
                ours.push(tmux(&theme, mode, &c));
            }
            let theirs = case["files"].as_object().unwrap();
            assert_eq!(ours.len(), theirs.len(), "{}", theme.name);
            for file in ours {
                assert_eq!(theirs[&file.path], file.content, "{}", file.path);
            }
        }
    }
}
