//! GNOME's own apps, whose settings are in dconf.
use std::path::Path;

use themespace::{Appearance, Colors, Error, Mode, Theme, slugify};

use super::{Change, Plan, darkest, each, lacks, single};
use crate::{
    dconf::setting,
    files::{File, mode_name},
    system::{System, read},
};

pub const PROFILES: &str = "org/gnome/terminal/legacy/profiles:";
/// The profile a new GNOME Terminal has.
const FIRST: &str = "b1dcc9dd-5262-4d8d-a863-c897e6d979b9";

/// The start of every setting of its default profile.
fn profile(s: &System) -> String {
    let id = read(&setting(s, &format!("{PROFILES}/default")));
    let id = id.ok().flatten().unwrap_or_default();
    let id = id.trim().trim_matches('\'');
    // It's part of a path.
    let is_one = id.len() == FIRST.len() && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    format!("{PROFILES}/:{}", if is_one { id } else { FIRST })
}

pub fn terminal(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let mode = darkest(theme, mode)?;
    let c = theme.colors(mode).ok_or_else(|| lacks(theme, mode))?;
    let ansi: Vec<_> = c.ansi.iter().map(|color| format!("'{color}'")).collect();
    let is = |color: themespace::Color| format!("'{color}'");
    let yes = || "true".to_owned();
    let all = [
        ("palette", format!("[{}]", ansi.join(", "))),
        ("foreground-color", is(c.foreground)),
        ("bold-color-same-as-fg", yes()),
        ("cursor-background-color", is(c.accent_fill)),
        ("cursor-foreground-color", is(c.accent_foreground)),
        ("cursor-colors-set", yes()),
        ("highlight-background-color", is(c.selection)),
        ("highlight-foreground-color", is(c.selection_foreground)),
        ("highlight-colors-set", yes()),
        ("background-color", is(c.background)),
        ("use-theme-colors", "false".to_owned()),
    ];
    let profile = profile(s);
    let changes = all.map(|(name, value)| Change {
        path: setting(s, &format!("{profile}/{name}")),
        content: value,
        why: format!("Set its {} to {}'s", name.replace('-', " "), theme.name),
    });
    Ok(Plan {
        changes: changes.into(),
        ..Plan::default()
    })
}

/// What Text Editor reads, with the one to change to when the computer does.
fn new_scheme(theme: &Theme, mode: Appearance, c: &Colors) -> File {
    let slug = slugify(&theme.name);
    let one = mode_name(mode);
    let mut about = format!("    <property name=\"variant\">{one}</property>\n");
    if [Appearance::Light, Appearance::Dark]
        .iter()
        .all(|m| theme.palette(*m).is_some())
    {
        for half in ["light", "dark"] {
            about += &format!("    <property name=\"{half}-variant\">{slug}-{half}</property>\n");
        }
    }
    let about = format!("  <metadata>\n{about}  </metadata>\n");
    scheme(theme, mode, c, "version=\"1.0\"", &about)
}

/// What gedit reads. It takes nothing it doesn't know.
fn old_scheme(theme: &Theme, mode: Appearance, c: &Colors) -> File {
    scheme(theme, mode, c, &format!("kind=\"{}\"", mode_name(mode)), "")
}

fn scheme(theme: &Theme, mode: Appearance, c: &Colors, kind: &str, about: &str) -> File {
    let name = theme.name.replace(char::is_control, " ");
    let name = name.replace('&', "&amp;").replace('<', "&lt;");
    let name = name.replace('"', "&quot;");
    let (slug, mode) = (slugify(&theme.name), mode_name(mode));
    let on = |color| format!("background=\"{color}\"");
    let text = |color| format!("foreground=\"{color}\"");
    let tint = |color, much| c.background.mix(color, much);
    let styles = [
        (
            "text",
            format!("{} {}", text(c.foreground), on(c.background)),
        ),
        (
            "selection",
            format!("{} {}", text(c.selection_foreground), on(c.selection)),
        ),
        ("cursor", text(c.accent)),
        ("current-line", on(c.surface)),
        (
            "line-numbers",
            format!("{} {}", text(c.muted), on(c.background)),
        ),
        ("current-line-number", text(c.foreground)),
        ("right-margin", text(c.border)),
        ("draw-spaces", text(c.border)),
        (
            "bracket-match",
            format!("{} bold=\"true\"", on(c.selection)),
        ),
        ("bracket-mismatch", text(c.error)),
        (
            "search-match",
            format!("{} {}", text(c.foreground), on(tint(c.warning, 0.4))),
        ),
        ("def:comment", text(c.syntax_comment)),
        ("def:keyword", text(c.syntax_keyword)),
        ("def:statement", text(c.syntax_keyword)),
        ("def:preprocessor", text(c.syntax_keyword)),
        ("def:string", text(c.syntax_string)),
        ("def:special-char", text(c.accent2)),
        ("def:constant", text(c.syntax_number)),
        ("def:number", text(c.syntax_number)),
        ("def:function", text(c.syntax_function)),
        ("def:type", text(c.syntax_type)),
        ("def:identifier", text(c.foreground)),
        ("def:operator", text(c.muted)),
        ("def:heading", format!("{} bold=\"true\"", text(c.accent))),
        ("def:link-text", text(c.accent)),
        ("def:error", text(c.error)),
        ("def:warning", text(c.warning)),
        ("def:note", text(c.info)),
        ("diff:added-line", text(c.success)),
        ("diff:removed-line", text(c.error)),
        ("diff:changed-line", text(c.warning)),
        ("diff:location", text(c.accent2)),
    ];
    let styles = styles.map(|(name, look)| format!("  <style name=\"{name}\" {look}/>\n"));
    File {
        path: format!("{slug}-{mode}.xml"),
        content: format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<style-scheme id=\"{slug}-{mode}\" name=\"{name} {mode}\" {kind}>\n{about}{}</style-scheme>\n",
            styles.concat(),
        ),
    }
}

/// Its schemes, and which setting names which.
fn schemes(
    s: &System,
    theme: &Theme,
    mode: Mode,
    make: fn(&Theme, Appearance, &Colors) -> File,
    folder: &str,
    names: [(&str, Appearance); 2],
) -> Result<Plan, Error> {
    let files = each(theme, mode, make);
    let last = files
        .last()
        .ok_or_else(|| lacks(theme, darkest(theme, mode).unwrap_or(Appearance::Dark)))?;
    let of = |wanted| {
        let same = files.iter().find(|(mode, _)| *mode == wanted);
        let (_, file) = same.unwrap_or(last);
        format!("'{}'", file.path.trim_end_matches(".xml"))
    };
    let mut set: Vec<_> = names
        .map(|(name, wanted)| (setting(s, name), of(wanted)))
        .into();
    set.dedup_by(|a, b| a.0 == b.0);
    let set = set.into_iter().map(|(path, content)| Change {
        path,
        content,
        why: format!("Set its color scheme to {}", theme.name),
    });
    let set: Vec<_> = set.collect();
    let mut changes: Vec<_> = files
        .iter()
        .map(|(mode, file)| Change {
            path: s.data[0].join(folder).join(&file.path),
            content: file.content.clone(),
            why: format!("Add the {} {} scheme", theme.name, mode_name(*mode)),
        })
        .collect();
    changes.extend(set);
    Ok(Plan {
        changes,
        ..Plan::default()
    })
}

pub const TEXT_EDITOR: &str = "org/gnome/TextEditor/style-scheme";

pub fn text_editor(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let name = (TEXT_EDITOR, Appearance::Dark);
    let mut plan = schemes(
        s,
        theme,
        mode,
        new_scheme,
        "gtksourceview-5/styles",
        [name, name],
    )?;
    if let Some(one) = single(mode) {
        plan.changes.push(Change {
            path: setting(s, "org/gnome/TextEditor/style-variant"),
            content: format!("'{}'", mode_name(one)),
            why: format!("Keep it {}", mode_name(one)),
        });
    }
    Ok(plan)
}

/// Whether an open one keeps what's typed as a draft, soon after.
pub fn keeps_drafts(s: &System) -> bool {
    let is = |name: &str, usual: &str| {
        let set = read(&setting(s, &format!("org/gnome/TextEditor/{name}")));
        set.is_ok_and(|set| set.is_none_or(|set| set.trim() == usual))
    };
    is("restore-session", "true") && is("auto-save-delay", "uint32 3")
}

pub const GEDIT: &str = "org/gnome/gedit/preferences/editor/style-scheme-for-dark-theme-variant";
const GEDIT_LIGHT: &str = "org/gnome/gedit/preferences/editor/style-scheme-for-light-theme-variant";

pub fn gedit(s: &System, theme: &Theme, mode: Mode, _: &Path) -> Result<Plan, Error> {
    let names = [(GEDIT_LIGHT, Appearance::Light), (GEDIT, Appearance::Dark)];
    schemes(
        s,
        theme,
        mode,
        old_scheme,
        "libgedit-gtksourceview-300/styles",
        names,
    )
}
