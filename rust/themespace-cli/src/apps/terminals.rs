//! Terminals, and what runs in all of one.
use std::path::{Path, PathBuf};

use themespace::{Appearance, Error, Mode, Theme, slugify};
use toml_edit::DocumentMut;

use super::{Change, Plan, darkest, single, version};
use crate::{
    files::mode_name,
    system::{System, read},
    templates,
};

/// Its settings file isn't what it should be.
fn odd(path: &Path, kind: &str) -> Error {
    let path = path.display();
    Error(format!("{path} isn't valid {kind}, so it was left alone."))
}

pub fn toml(path: &Path) -> Result<DocumentMut, Error> {
    let text = read(path)?.unwrap_or_default();
    text.parse().map_err(|_| odd(path, "TOML"))
}

/// The one to show for an appearance, or the only one in use.
fn shown(mode: Mode, asked: Appearance) -> Appearance {
    single(mode).unwrap_or(asked)
}

/// kitty reads these by itself, and picks by the computer's light and dark.
pub fn kitty(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    if version(s, "kitty").is_some_and(|version| version < (0, 38)) {
        return Err(Error("It takes themes from version 0.38 on.".to_owned()));
    }
    let file = |name: &str, asked| Change {
        path: s
            .config
            .join("kitty")
            .join(format!("{name}-theme.auto.conf")),
        content: templates::file("kitty", theme, shown(mode, asked)).content,
        why: format!("Set its {name} colors to {}", theme.name),
    };
    let otherwise = darkest(theme, mode)?;
    Ok(Plan {
        changes: vec![
            file("dark", Appearance::Dark),
            file("light", Appearance::Light),
            file("no-preference", otherwise),
        ],
        ..Plan::default()
    })
}

pub fn alacritty_file(s: &System) -> PathBuf {
    let usual = s.config.join("alacritty/alacritty.toml");
    let places = [
        usual.clone(),
        s.config.join("alacritty.toml"),
        s.home.join(".alacritty.toml"),
    ];
    places.into_iter().find(|p| p.exists()).unwrap_or(usual)
}

/// In its own file, as colors there hide any it includes. It reads it again itself.
pub fn alacritty(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = alacritty_file(s);
    let mut settings = toml(&path)?;
    let mode = darkest(theme, mode)?;
    let colors = templates::file("alacritty", theme, mode).content;
    settings.remove("colors");
    let rest = settings.to_string();
    let gap = if rest.trim().is_empty() { "" } else { "\n" };
    Ok(Plan {
        changes: vec![Change {
            path,
            content: format!("{}{gap}{colors}", ended(rest)),
            why: format!("Set its colors to {}", theme.name),
        }],
        ..Plan::default()
    })
}

/// With a line break at its end, unless it's empty.
pub fn ended(mut text: String) -> String {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Colors in its own file too: the last ones count.
pub fn foot(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = s.config.join("foot/foot.ini");
    let is_new = version(s, "foot").is_none_or(|version| version >= (1, 26));
    let colors = |mode| templates::file("foot", theme, mode).content;
    let named = |section: &str, mode| colors(mode).replacen("[colors]", section, 1);
    let first = darkest(theme, mode)?;
    let ours = match is_new {
        true => format!(
            "{}\n{}",
            named("[colors-dark]", shown(mode, Appearance::Dark)),
            named("[colors-light]", shown(mode, Appearance::Light)),
        ),
        false => colors(first),
    };
    let text = read(&path)?.unwrap_or_default();
    let sections = ["colors", "colors2", "colors-dark", "colors-light"];
    let content = in_sections(&text, &sections, &ours);
    Ok(Plan {
        changes: vec![Change {
            path,
            content,
            why: format!("Set its colors to {}", theme.name),
        }],
        ..Plan::default()
    })
}

/// Puts ours at the end, in place of the sections with these names.
pub fn in_sections(text: &str, names: &[&str], ours: &str) -> String {
    let mut is_theirs = false;
    let keep = |line: &&str| {
        if let Some(name) = line.trim().strip_prefix('[') {
            is_theirs = names.contains(&name.split(']').next().unwrap_or_default());
        }
        !is_theirs
    };
    let rest: String = text.split_inclusive('\n').filter(keep).collect();
    let gap = if rest.trim().is_empty() { "" } else { "\n" };
    format!("{}{gap}{ours}", ended(rest))
}

pub fn wezterm_file(s: &System) -> PathBuf {
    let usual = s.config.join("wezterm/wezterm.lua");
    super::first_of([s.home.join(".wezterm.lua"), usual.clone()], &usual)
}

/// Its settings are a program, which ends by giving back a table. One line before
/// that gives the table the colors.
pub fn wezterm(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    const MARK: &str = "-- ThemeSpace";
    let path = wezterm_file(s);
    let folder = s.config.join("wezterm");
    let text = read(&path)?.unwrap_or_else(|| "local config = {}\n\nreturn config\n".to_owned());
    let mut lines: Vec<_> = text
        .split('\n')
        .filter(|line| !line.ends_with(MARK))
        .collect();
    let end = lines.iter().rposition(|line| {
        let line = line.trim();
        !line.is_empty() && !line.starts_with("--")
    });
    let table = end.and_then(|at| {
        let name = lines[at]
            .strip_prefix("return ")?
            .trim()
            .trim_end_matches(';');
        let is_name = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        is_name.then_some((at, name))
    });
    let Some((at, table)) = table else {
        let path = path.display();
        return Err(Error(format!(
            "{path} has to end with a line like \"return config\" for a theme to go in."
        )));
    };
    let line = format!("require(\"themespace\")({table}) {MARK}");
    lines.insert(at, &line);
    let content = lines.join("\n");
    let palette = |asked| -> Result<String, Error> {
        let mode = shown(mode, asked);
        let c = theme
            .colors(mode)
            .ok_or_else(|| super::lacks(theme, mode))?;
        let list = |colors: &[themespace::Color]| {
            let colors: Vec<_> = colors.iter().map(|color| format!("\"{color}\"")).collect();
            colors.join(", ")
        };
        Ok(format!(
            r#"{{
    foreground = "{}",
    background = "{}",
    cursor_bg = "{}",
    cursor_fg = "{}",
    cursor_border = "{}",
    selection_bg = "{}",
    selection_fg = "{}",
    split = "{}",
    ansi = {{ {} }},
    brights = {{ {} }},
    tab_bar = {{
      background = "{surface}",
      active_tab = {{ bg_color = "{}", fg_color = "{ink}" }},
      inactive_tab = {{ bg_color = "{surface}", fg_color = "{quiet}" }},
      inactive_tab_hover = {{ bg_color = "{hover}", fg_color = "{ink}" }},
      new_tab = {{ bg_color = "{surface}", fg_color = "{quiet}" }},
      new_tab_hover = {{ bg_color = "{hover}", fg_color = "{ink}" }},
    }},
  }}"#,
            c.foreground,
            c.background,
            c.accent_fill,
            c.accent_foreground,
            c.accent_fill,
            c.selection,
            c.selection_foreground,
            c.border,
            list(&c.ansi[..8]),
            list(&c.ansi[8..]),
            c.background,
            surface = c.surface,
            ink = c.foreground,
            quiet = c.muted,
            hover = c.hover,
        ))
    };
    let module = format!(
        r#"-- The colors ThemeSpace gives WezTerm. This file is written again with each theme.
local wezterm = require("wezterm")
local themes = {{
  dark = {},
  light = {},
}}

return function(config)
  local look = wezterm.gui and wezterm.gui.get_appearance() or "Dark"
  local colors = look:find("Light") and themes.light or themes.dark
  config.color_scheme = nil
  config.colors = colors
end
"#,
        palette(Appearance::Dark)?,
        palette(Appearance::Light)?,
    );
    Ok(Plan {
        changes: vec![
            Change {
                path: folder.join("themespace.lua"),
                content: module,
                why: format!("Add the {} colors", theme.name),
            },
            Change {
                path,
                content,
                why: "Use the colors ThemeSpace gives it".to_owned(),
            },
        ],
        ..Plan::default()
    })
}

pub fn zellij(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let folder = s.config.join("zellij");
    let path = folder.join("config.kdl");
    let slug = slugify(&theme.name);
    let named = |mode| format!("{slug}-{}", mode_name(mode));
    let follows = version(s, "zellij").is_none_or(|version| version >= (0, 45));
    let lines = match single(mode).filter(|_| follows) {
        None if follows => format!(
            "theme_dark \"{}\"\ntheme_light \"{}\"\n",
            named(Appearance::Dark),
            named(Appearance::Light),
        ),
        _ => format!("theme \"{}\"\n", named(darkest(theme, mode)?)),
    };
    let text = read(&path)?.unwrap_or_default();
    let mut depth = 0_i32;
    let keep = |line: &&str| {
        let is_top = depth == 0;
        let code = line.split("//").next().unwrap_or_default();
        depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
        let word = code.split_whitespace().next().unwrap_or_default();
        !(is_top && matches!(word, "theme" | "theme_dark" | "theme_light"))
    };
    let rest: String = text.split_inclusive('\n').filter(keep).collect();
    let themes = templates::files("zellij", theme, mode).into_iter();
    let mut changes: Vec<_> = themes
        .map(|file| Change {
            path: folder.join("themes").join(file.path),
            content: file.content,
            why: format!("Add the {} theme", theme.name),
        })
        .collect();
    changes.push(Change {
        path,
        content: ended(rest) + &lines,
        why: format!("Set its theme to {}", theme.name),
    });
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}
