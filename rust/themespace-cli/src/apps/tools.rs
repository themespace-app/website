//! What runs in a terminal, or over the desktop.
use std::path::{Path, PathBuf};

use themespace::{Appearance, Error, Mode, Theme, slugify};
use toml_edit::{InlineTable, Item, Table, value};

use super::{
    Change, Plan, darkest, lacks, set_line, single,
    terminals::{ended, toml},
};
use crate::{
    files::mode_name,
    system::{System, read, variable},
    templates,
};

/// A theme file for the dark one, and the settings that name it.
fn with_theme(
    s: &System,
    [app, folder, settings]: [&str; 3],
    theme: &Theme,
    mode: Mode,
    set: impl FnOnce(&Path, &str) -> Result<String, Error>,
) -> Result<Plan, Error> {
    let folder = s.config.join(folder);
    let path = folder.join(settings);
    let file = templates::file(app, theme, darkest(theme, mode)?);
    let name = file.path.split('.').next().unwrap_or_default().to_owned();
    Ok(Plan {
        changes: vec![
            Change {
                path: folder.join("themes").join(file.path),
                content: file.content,
                why: format!("Add the {} theme", theme.name),
            },
            Change {
                content: set(&path, &name)?,
                path,
                why: format!("Set its theme to {}", theme.name),
            },
        ],
        ..Plan::default()
    })
}

pub fn helix(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let places = ["helix", "helix", "config.toml"];
    with_theme(s, places, theme, mode, |path, name| {
        let mut settings = toml(path)?;
        settings["theme"] = value(name);
        Ok(settings.to_string())
    })
}

pub fn btop(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let places = ["btop", "btop", "btop.conf"];
    with_theme(s, places, theme, mode, |path, name| {
        let text = read(path)?.unwrap_or_default();
        let counts = |line: &str| {
            let rest = line.trim_start().strip_prefix("color_theme");
            rest.is_some_and(|rest| rest.trim_start().starts_with('='))
        };
        Ok(set_line(
            &text,
            counts,
            &format!("color_theme = \"{name}\""),
        ))
    })
}

pub fn rofi(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let places = ["rofi", "rofi", "config.rasi"];
    with_theme(s, places, theme, mode, |path, name| {
        const MARK: &str = "/* ThemeSpace */";
        let text = read(path)?.unwrap_or_default();
        // It drops every theme before the last one.
        let line = format!("@theme \"{name}\" {MARK}");
        Ok(set_line(&text, |line| line.ends_with(MARK), &line))
    })
}

pub fn starship_file(s: &System) -> PathBuf {
    variable("STARSHIP_CONFIG").unwrap_or_else(|| s.config.join("starship.toml"))
}

/// The names its styles use mean the theme's colors, so every prompt wears it.
pub fn starship(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = starship_file(s);
    let mode = darkest(theme, mode)?;
    let c = theme.colors(mode).ok_or_else(|| lacks(theme, mode))?;
    let mut settings = toml(&path)?;
    let name = slugify(&theme.name).replace('-', "_");
    let names = [
        "black", "red", "green", "yellow", "blue", "purple", "cyan", "white",
    ];
    let mut palette = InlineTable::new();
    for (i, color) in c.ansi.iter().enumerate() {
        let bright = if i >= 8 { "bright-" } else { "" };
        palette.insert(
            format!("{bright}{}", names[i % 8]),
            color.to_string().into(),
        );
    }
    let own = [
        ("background", c.background),
        ("surface", c.surface),
        ("foreground", c.foreground),
        ("muted", c.muted),
        ("accent", c.accent),
        ("success", c.success),
        ("warning", c.warning),
        ("error", c.error),
        ("info", c.info),
    ];
    for (name, color) in own {
        palette.insert(name, color.to_string().into());
    }
    settings["palette"] = value(&*name);
    let palettes = settings.entry("palettes").or_insert_with(|| {
        let mut table = Table::new();
        table.set_implicit(true);
        Item::Table(table)
    });
    let Some(palettes) = palettes.as_table_like_mut() else {
        return Err(Error(format!("{} has odd palettes.", path.display())));
    };
    let mut palette = palette.into_table();
    palette.decor_mut().set_prefix("\n");
    palettes.insert(&name, Item::Table(palette));
    Ok(Plan {
        changes: vec![Change {
            path,
            content: settings.to_string(),
            why: format!("Set its palette to {}", theme.name),
        }],
        ..Plan::default()
    })
}

pub fn neovim_file(s: &System) -> PathBuf {
    let folder = s.config.join("nvim");
    super::first_of(
        [folder.join("init.lua"), folder.join("init.vim")],
        &folder.join("init.lua"),
    )
}

/// It asks the terminal whether it's light or dark, so one file answers for both.
pub fn neovim(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = neovim_file(s);
    let slug = slugify(&theme.name);
    let name = format!("{slug}-auto");
    let part = |asked| {
        let asked = single(mode).unwrap_or(asked);
        let text = templates::file("neovim", theme, asked).content;
        // Its name is what's read again when light and dark change.
        let named = format!("{:?}", format!("{slug}-{}", mode_name(asked)));
        let text = text.replacen(&named, &format!("{name:?}"), 1);
        let is_background = |line: &&str| line.starts_with("vim.o.background");
        let lines = text
            .lines()
            .filter(|line| single(mode).is_some() || !is_background(line));
        lines.map(|line| format!("  {line}\n")).collect::<String>()
    };
    let content = format!(
        "if vim.o.background == \"light\" then\n{}else\n{}end\n",
        part(Appearance::Light),
        part(Appearance::Dark),
    );
    let is_lua = path.extension().is_some_and(|e| e == "lua");
    let (line, mark) = match is_lua {
        true => (
            format!("vim.cmd.colorscheme(\"{name}\") -- ThemeSpace"),
            "-- ThemeSpace",
        ),
        false => (format!("colorscheme {name} \" ThemeSpace"), "\" ThemeSpace"),
    };
    let text = read(&path)?.unwrap_or_default();
    let set = in_place_of(&text, |line| line.ends_with(mark) || is_scheme(line), &line);
    Ok(Plan {
        changes: vec![
            Change {
                path: s.config.join("nvim/colors").join(format!("{name}.lua")),
                content,
                why: format!("Add the {} colors", theme.name),
            },
            Change {
                path,
                content: set,
                why: format!("Set its colors to {}", theme.name),
            },
        ],
        ..Plan::default()
    })
}

/// What gives an open one a person's own colors back: their line, or none.
pub fn neovim_own(s: &System) -> String {
    let path = neovim_file(s);
    let text = read(&path).ok().flatten().unwrap_or_default();
    let line = text.lines().rfind(|line| is_scheme(line));
    match line {
        Some(line) if path.extension().is_some_and(|e| e == "lua") => format!("lua {line}"),
        Some(line) => line.to_owned(),
        None => "colorscheme default".to_owned(),
    }
}

/// A line that only sets a colorscheme. Most also set the background, after which
/// Neovim no longer asks the terminal.
pub fn is_scheme(line: &str) -> bool {
    let line = line.trim_end();
    let lua = line.strip_prefix("vim.cmd").map(|rest| {
        let rest = rest.trim_start_matches(['.', ' ', '(', '[', '"', '\'', ':']);
        rest.starts_with("colorscheme") && line.matches('(').count() == line.matches(')').count()
    });
    let vim = || line.starts_with("colorscheme ") || line.starts_with("colo ");
    // One that goes on in the next line has to stay whole.
    lua.unwrap_or_else(vim) && !line.ends_with(['(', '[', '{', ',', '.'])
}

/// Sets a line where the last one that counts is, and takes out the others.
pub fn in_place_of(text: &str, counts: impl Fn(&str) -> bool, line: &str) -> String {
    let set = set_line(text, &counts, line);
    let is_kept = |l: &&str| *l == line || !counts(l);
    set.split('\n')
        .filter(is_kept)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Its settings are YAML, and only what's under `gui` changes.
pub fn lazygit(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let path = s.config.join("lazygit/config.yml");
    let text = read(&path)?.unwrap_or_default();
    let of = |asked, key: &str| {
        let text = templates::file("lazygit", theme, single(mode).unwrap_or(asked)).content;
        let (_, colors) = text.split_once("  theme:\n").expect("it has a theme");
        format!("  {key}:\n{colors}")
    };
    // An older one that doesn't know light from dark shows the first.
    let first = darkest(theme, mode)?;
    let ours = [of(first, "theme"), of(Appearance::Light, "lightTheme")].concat();
    let content = under(
        &text,
        &["gui"],
        &["theme", "darkTheme", "lightTheme"],
        &ours,
    )
    .ok_or_else(|| {
        let path = path.display();
        Error(format!(
            "{path} is written in a way it can't change, so it was left alone."
        ))
    })?;
    Ok(Plan {
        changes: vec![Change {
            path,
            content,
            why: format!("Set its colors to {}", theme.name),
        }],
        ..Plan::default()
    })
}

/// Puts lines, set in by two, at the start of what's under a name, and takes those keys
/// out of it. The names are one inside the other, and the lines start with the last.
/// Nothing if it's written some other way.
pub fn under(text: &str, names: &[&str], keys: &[&str], ours: &str) -> Option<String> {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let is_code = |line: &str| !line.trim().is_empty() && !line.trim_start().starts_with('#');
    let (name, deeper) = names.split_first()?;
    let start = format!("{name}:");
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let quoted = format!("\"{name}\"");
    let is_it = |line: &&str| line.starts_with(&start) || line.starts_with(&quoted);
    let Some(at) = lines.iter().position(is_it) else {
        // All of it on one line, or a list.
        let is_odd = lines.iter().find(|line| is_code(line));
        let is_odd = is_odd.is_some_and(|line| line.starts_with(['{', '[', '-', ' ']));
        return (!is_odd).then(|| format!("{}{start}\n{ours}", ended(text.to_owned())));
    };
    let rest = lines[at].strip_prefix(&start)?.split('#').next()?.trim();
    if !rest.is_empty() && rest != "{}" {
        return None;
    }
    let is_end = |line: &&str| is_code(line) && depth(line) == 0;
    let inside = &lines[at + 1..];
    let end = inside.iter().position(is_end).unwrap_or(inside.len());
    let (inside, after) = inside.split_at(end);
    let step = inside
        .iter()
        .find(|line| is_code(line))
        .map_or(2, |line| depth(line));
    if inside.iter().any(|line| line.starts_with('\t')) {
        return None;
    }
    let mut out = lines[..at].concat() + &start + "\n";
    if !deeper.is_empty() {
        // The same again, as if what's in it was all there is.
        let line = |line: &&str| line.get(step.min(depth(line))..).map(str::to_owned);
        let inner: String = inside.iter().filter_map(line).collect();
        let ours: String = ours
            .split_inclusive('\n')
            .skip(1)
            .map(|l| &l[2..])
            .collect();
        for line in under(&inner, deeper, keys, &ours)?.split_inclusive('\n') {
            if !line.trim().is_empty() {
                out += &" ".repeat(step);
            }
            out += line;
        }
        return Some(out + &after.concat());
    }
    for line in ours.split_inclusive('\n') {
        let deep = depth(line) / 2 * step;
        out += &" ".repeat(deep);
        out += line.trim_start();
    }
    let mut is_ours = false;
    for line in inside {
        if is_code(line) && depth(line) <= step {
            let key = line.trim_start().split(':').next().unwrap_or_default();
            is_ours = keys.contains(&key.trim_matches('"'));
        }
        if !is_ours {
            out += line;
        }
    }
    Some(ended(out) + &after.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neovim_wears_one_colorscheme() {
        for own in [
            "vim.cmd.colorscheme(\"a\")",
            "vim.cmd.colorscheme 'a'",
            "vim.cmd(\"colorscheme a\")",
            "vim.cmd [[colorscheme a]]",
            "colorscheme a",
        ] {
            assert!(is_scheme(own), "{own}");
            let text = format!("x\n{own}\ny\n{own}\nz\n");
            assert_eq!(
                in_place_of(&text, is_scheme, "colorscheme b"),
                "x\ny\ncolorscheme b\nz\n"
            );
        }
        for other in [
            "  vim.cmd.colorscheme(\"a\")",
            "vim.cmd.colorscheme(",
            "vim.cmd([[",
            "vim.cmd(\"syntax on\")",
            "-- colorscheme a",
        ] {
            assert!(!is_scheme(other), "{other}");
        }
    }

    #[test]
    fn only_the_colors_under_gui_change() {
        let set = |text: &str| under(text, &["gui"], &["theme"], "  theme:\n    a:\n      - b\n");
        let new = "gui:\n  theme:\n    a:\n      - b\n";
        assert_eq!(set("").unwrap(), new);
        assert_eq!(set("git: {}\n").unwrap(), format!("git: {{}}\n{new}"));
        assert_eq!(set("gui: {}\nos: x\n").unwrap(), format!("{new}os: x\n"));
        let own = "# mine\ngui:\n    theme:\n        c:\n        - d\n    wide: 1 # x\n\nos: y";
        let now = "# mine\ngui:\n    theme:\n        a:\n            - b\n    wide: 1 # x\n\nos: y";
        assert_eq!(set(own).unwrap(), now);
        assert_eq!(set(now).unwrap(), now);
        assert!(set("gui: { theme: x }\n").is_none());
        assert!(set("{ gui: {} }\n").is_none());
    }
}
