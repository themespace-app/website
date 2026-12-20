use std::collections::BTreeSet;

use crate::{
    Added, Appearance, Color, Error, Palette, Parent, Settings, Theme, colors, image, parse,
};

/// One of the colours a theme chooses, for an editor to list.
#[derive(Clone, Copy, Debug)]
pub struct Role {
    pub label: &'static str,
    name: &'static str,
    get: fn(&Palette) -> Color,
    set: fn(&mut Palette, Color),
    /// Colours worked out from this one unless a theme sets them itself.
    follow: &'static [&'static str],
}

impl Role {
    /// The name ThemeSpace uses for it, as in [`Shade`].
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The names of colours that change along with this one.
    pub fn follows(&self) -> &'static [&'static str] {
        self.follow
    }
}

macro_rules! role {
    ($field:ident, $label:literal, $($follow:literal),*) => {
        Role {
            label: $label,
            name: stringify!($field),
            get: |p| p.$field,
            set: |p, c| p.$field = c,
            follow: &[$($follow),*],
        }
    };
}

/// The colours a theme chooses, in the order to show them.
pub const ROLES: [Role; 8] = [
    role!(
        background,
        "Background",
        "elevated",
        "border",
        "hover",
        "selection",
        "ansi0"
    ),
    role!(surface, "Panels", "input"),
    role!(foreground, "Text", "selectionForeground", "ansi7"),
    role!(muted, "Quiet text", "syntaxComment", "ansi8"),
    role!(
        accent,
        "Accent",
        "accentFill",
        "accentForeground",
        "focus",
        "selection",
        "syntaxKeyword",
        "syntaxFunction",
        "chart1",
        "ansi4",
        "ansi12"
    ),
    role!(
        success,
        "Success",
        "accent2",
        "accent2Foreground",
        "chart2",
        "ansi2",
        "ansi10"
    ),
    role!(
        warning,
        "Warning",
        "accent3",
        "accent3Foreground",
        "syntaxString",
        "chart3",
        "ansi3",
        "ansi11"
    ),
    role!(error, "Error", "chart4", "ansi1", "ansi9"),
];

/// One of every colour a theme can set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shade {
    pub label: &'static str,
    /// The name ThemeSpace uses for it.
    pub name: &'static str,
}

/// Colours that belong together, for an editor that shows all of them.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub title: &'static str,
    pub shades: &'static [Shade],
}

macro_rules! groups {
    ($($title:literal: $($name:literal $label:literal),*;)*) => {
        &[$(Group {
            title: $title,
            shades: &[$(Shade { label: $label, name: $name }),*],
        }),*]
    };
}

/// More than [`ROLES`]: also the ones worked out from those unless they're set.
pub const GROUPS: &[Group] = groups! {
    "Foundation":
        "background" "Background", "surface" "Panels", "elevated" "Raised panels",
        "input" "Text fields", "foreground" "Text", "muted" "Quiet text",
        "border" "Borders", "hover" "Hover";
    "Accents":
        "accent" "Accent", "accentFill" "Main buttons", "accentForeground" "Text on buttons",
        "focus" "Focus ring", "selection" "Selection", "selectionForeground" "Selected text",
        "accent2" "Second accent", "accent3" "Third accent";
    "Status":
        "success" "Success", "warning" "Warning", "error" "Error", "info" "Info";
    "Code":
        "syntaxKeyword" "Keywords", "syntaxString" "Strings", "syntaxNumber" "Numbers",
        "syntaxFunction" "Functions", "syntaxType" "Types", "syntaxComment" "Comments";
};

/// A theme being made or edited. Nothing changes until it's saved with
/// [`Settings::save`].
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub name: String,
    theme: Theme,
    edits: bool,
    /// Worked-out colours picked by hand, which no longer follow.
    picked: BTreeSet<(bool, &'static str)>,
}

impl Draft {
    /// A new theme that starts as a copy of this one.
    pub fn from_theme(theme: &Theme) -> Self {
        own(theme.clone(), format!("{} copy", theme.name))
    }

    /// Whether it changes a theme the person already has.
    pub fn is_edit(&self) -> bool {
        self.edits
    }

    /// The theme as it is so far, to draw a picture of.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    pub fn color(&self, role: &Role, appearance: Appearance) -> Option<Color> {
        self.theme.palette(appearance).map(role.get)
    }

    /// Changes a colour, and lets the ones that go with it follow.
    pub fn set_color(&mut self, role: &Role, appearance: Appearance, color: Color) {
        let Some(mut palette) = self.theme.palette(appearance).cloned() else {
            return;
        };
        if (role.get)(&palette) == color {
            return;
        }
        (role.set)(&mut palette, color);
        for name in role.follow {
            if !self
                .picked
                .contains(&(appearance == Appearance::Dark, name))
            {
                palette.overrides.remove(*name);
            }
        }
        self.theme.set_palette(appearance, palette);
    }

    /// Any of the colours in [`GROUPS`], whether it's set or worked out.
    pub fn shade(&self, shade: &Shade, appearance: Appearance) -> Option<Color> {
        // As the theme has it, before its contrast is applied.
        let colors = colors::resolve(self.theme.palette(appearance)?, appearance, 100.0);
        colors
            .iter()
            .find(|(name, _)| name == shade.name)
            .map(|(_, color)| color)
    }

    /// Changes one of the colours in [`GROUPS`]. One that's worked out stays as
    /// it's picked here when the colour it comes from changes.
    pub fn set_shade(&mut self, shade: &Shade, appearance: Appearance, color: Color) {
        if self.shade(shade, appearance) == Some(color) {
            return;
        }
        if let Some(role) = ROLES.iter().find(|r| r.name == shade.name) {
            return self.set_color(role, appearance, color);
        }
        let Some(mut palette) = self.theme.palette(appearance).cloned() else {
            return;
        };
        palette.overrides.insert(shade.name.to_owned(), color);
        self.picked
            .insert((appearance == Appearance::Dark, shade.name));
        self.theme.set_palette(appearance, palette);
    }

    /// Takes its colours, light and dark, from a picture's pixels, four bytes
    /// each (RGBA). Make it no larger than [`IMAGE_SIDE`](crate::IMAGE_SIDE) first.
    pub fn use_image(&mut self, pixels: &[u8]) -> Result<(), Error> {
        for (appearance, palette) in image::palettes(pixels)? {
            self.theme.set_palette(appearance, palette);
        }
        self.picked.clear();
        Ok(())
    }
}

impl Settings {
    /// A new theme that starts with the colours in use.
    pub fn create(&self) -> Draft {
        let light = self.theme(Appearance::Light);
        let mut theme = self.theme(Appearance::Dark).clone();
        if let Some(palette) = light.palette(Appearance::Light) {
            theme.set_palette(Appearance::Light, palette.clone());
        }
        own(theme, "My theme".to_owned())
    }

    /// A copy of a theme, to change.
    pub fn copy(&self, id: &str) -> Option<Draft> {
        self.find(id).map(Draft::from_theme)
    }

    /// One of the person's own themes, to change.
    pub fn edit(&self, id: &str) -> Option<Draft> {
        let theme = &self.added().iter().find(|a| a.theme.id == id)?.theme;
        Some(Draft {
            name: theme.name.clone(),
            theme: theme.clone(),
            edits: true,
            picked: BTreeSet::new(),
        })
    }

    /// Keeps a draft. A new theme is used at once; an edited one changes
    /// wherever it's in use. Returns its ID.
    pub fn save(&mut self, draft: Draft) -> Result<String, Error> {
        let Draft {
            name,
            mut theme,
            edits,
            ..
        } = draft;
        if name.trim().is_empty() {
            return Err(Error("Give the theme a name.".to_owned()));
        }
        theme.name = name;
        if !edits {
            theme.id = parse::slugify(&theme.name);
        }
        // The same rules as any theme file, so it can always be shared.
        let theme = Theme::from_json(&theme.to_json())?;
        if !edits {
            return Ok(self.add_new(theme));
        }
        let id = theme.id.clone();
        // Saved as it was, it still is what its code stands for.
        if !self.added().iter().any(|a| a.theme == theme) {
            self.keep(Added {
                theme,
                code: None,
                private: false,
            });
        }
        Ok(id)
    }

    /// Unlike `add`, never takes the place of one with the same name.
    fn add_new(&mut self, mut theme: Theme) -> String {
        let wanted = theme.id.clone();
        let mut n = 1;
        while self.find(&theme.id).is_some() {
            n += 1;
            theme.id = format!("{wanted}-{n}");
        }
        self.add(theme, None)
    }
}

/// A theme of the person's own, crediting the one it came from.
fn own(mut theme: Theme, name: String) -> Draft {
    theme.parent = Some(Parent {
        id: theme.id.clone(),
        name: theme.name.clone(),
        author: theme.author.clone(),
        version: None,
    });
    theme.author = "You".to_owned();
    theme.license = "Unspecified".to_owned();
    theme.description = String::new();
    Draft {
        name,
        theme,
        edits: false,
        picked: BTreeSet::new(),
    }
}
