//! Which of a theme's colours something in an app was drawn in.
use crate::{Color, Colors, GROUPS, ROLES, Shade};

/// Rounding, when a see-through colour is worked back.
const SAME: i32 = 3;

/// How a colour was used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Use {
    Fill,
    Line,
    Text,
}

impl Use {
    /// Where to look first, since a theme can use one colour for several things.
    fn usual(self) -> &'static [&'static str] {
        match self {
            Self::Fill => &[
                "background",
                "surface",
                "elevated",
                "input",
                "accentFill",
                "accent",
                "selection",
                "hover",
            ],
            Self::Line => &["border", "focus", "accent", "muted"],
            Self::Text => &["foreground", "muted", "accent"],
        }
    }
}

impl Colors {
    /// The theme's colour that something was drawn in, if it's one of them.
    pub fn shade_of(&self, drawn: Color, how: Use) -> Option<&'static Shade> {
        let of = |c: Color| [c.r, c.g, c.b].map(i32::from);
        let drawn = of(drawn);
        let theme: Vec<(String, [i32; 3])> =
            self.iter().map(|(name, color)| (name, of(color))).collect();
        let apart =
            |a: [i32; 3], b: [i32; 3]| (0..3).map(|i| (a[i] - b[i]).abs()).max().unwrap_or(0);
        let all = || GROUPS.iter().flat_map(|group| group.shades);
        let named = |name: &str| all().find(|shade| shade.name == name);
        let is = |shade: &Shade, within: i32| {
            let mut same = theme.iter().filter(|(name, _)| name == shade.name);
            same.any(|(_, color)| apart(*color, drawn) <= within)
        };
        let usual = how.usual().iter().filter_map(|name| named(name));
        // The colours a theme chooses come before the ones worked out from them.
        let chosen = ROLES.iter().filter_map(|role| named(role.name()));
        let mut list = usual.chain(chosen).chain(all());
        // Two of a theme's colours can be closer than rounding is.
        let exact = list.clone().find(|shade| is(shade, 0));
        if let Some(shade) = exact.or_else(|| list.find(|shade| is(shade, SAME))) {
            return Some(shade);
        }
        // Buttons and cards are the background with a little of the text in it.
        let (back, text) = (of(self.background), of(self.foreground));
        let mixed = (0..=30).any(|step| {
            let mix = |i: usize| back[i] + (text[i] - back[i]) * step / 100;
            apart([mix(0), mix(1), mix(2)], drawn) <= SAME
        });
        (how == Use::Fill && mixed)
            .then(|| named("background"))
            .flatten()
    }
}
