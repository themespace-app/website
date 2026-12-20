//! Colours from a picture. Mirrors `web/lib/palette-tools.ts`, which owns this
//! maths; fixtures written from it hold the two together.
use std::collections::{BTreeMap, HashMap};

use crate::{Appearance, Color, Error, Palette};

/// A picture no wider or taller than this has all the colours a theme needs.
pub const IMAGE_SIDE: u32 = 240;
const LIMIT: usize = 10;
const WHITE: Color = Color::hex(0xffffff);
const BLACK: Color = Color::hex(0x000000);

#[derive(Clone, Copy)]
struct Point {
    channels: [f64; 3],
    weight: f64,
}

struct Found {
    color: Color,
    share: f64,
    traits: Traits,
}

#[derive(Clone, Copy)]
struct Traits {
    hue: f64,
    chroma: f64,
    lightness: f64,
    saturation: f64,
}

/// A light and a dark palette from a picture's pixels, four bytes each (RGBA).
pub(crate) fn palettes(pixels: &[u8]) -> Result<[(Appearance, Palette); 2], Error> {
    let colors = extract(pixels)?;
    let roles = Roles::suggest(&colors);
    Ok([Appearance::Light, Appearance::Dark].map(|a| (a, create(&colors, &roles, a))))
}

fn color(channels: [f64; 3]) -> Color {
    let [r, g, b] = channels.map(|c| c.round().clamp(0.0, 255.0) as u8);
    Color { r, g, b }
}

fn channels(c: Color) -> [f64; 3] {
    [c.r, c.g, c.b].map(f64::from)
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    2.0 * d[0] * d[0] + 4.0 * d[1] * d[1] + 3.0 * d[2] * d[2]
}

/// The first of the highest, as the website picks.
fn best(
    candidates: impl IntoIterator<Item = usize>,
    score: impl Fn(usize) -> f64,
) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for i in candidates {
        let score = score(i);
        if best.is_none_or(|(_, b)| score > b) {
            best = Some((i, score));
        }
    }
    best.map(|(i, _)| i)
}

fn extract(pixels: &[u8]) -> Result<Vec<Found>, Error> {
    let mut bins: Vec<Point> = Vec::new();
    let mut places = HashMap::new();
    for &[r, g, b, a] in pixels.as_chunks::<4>().0 {
        if a < 32 {
            continue;
        }
        let weight = f64::from(a) / 255.0;
        let key = u32::from(r >> 4) << 8 | u32::from(g >> 4) << 4 | u32::from(b >> 4);
        let place = *places.entry(key).or_insert_with(|| {
            bins.push(Point {
                channels: [0.0; 3],
                weight: 0.0,
            });
            bins.len() - 1
        });
        let bin = &mut bins[place];
        for (sum, channel) in bin.channels.iter_mut().zip([r, g, b]) {
            *sum += f64::from(channel) * weight;
        }
        bin.weight += weight;
    }
    for bin in &mut bins {
        bin.channels = bin.channels.map(|c| c / bin.weight);
    }
    bins.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    let Some(first) = bins.first() else {
        return Err(Error(
            "This image is transparent. Choose one with visible colors.".to_owned(),
        ));
    };
    let mut centers = vec![first.channels];
    while centers.len() < LIMIT.min(bins.len()) {
        let mut next = None;
        let mut score = 0.0;
        for point in &bins {
            let nearest = centers
                .iter()
                .map(|c| distance(*c, point.channels))
                .fold(f64::INFINITY, f64::min);
            let candidate = nearest * point.weight.sqrt();
            if nearest > 144.0 && candidate > score {
                next = Some(point.channels);
                score = candidate;
            }
        }
        match next {
            Some(channels) => centers.push(channels),
            None => break,
        }
    }
    let empty = Point {
        channels: [0.0; 3],
        weight: 0.0,
    };
    let mut groups = Vec::new();
    // Each group's densest bin: flat fills are exact there.
    let mut peaks = Vec::new();
    for _ in 0..12 {
        groups = vec![empty; centers.len()];
        peaks = vec![empty; centers.len()];
        for point in &bins {
            let nearest = best(0..centers.len(), |i| -distance(centers[i], point.channels))
                .expect("there is a center");
            if point.weight > peaks[nearest].weight {
                peaks[nearest] = *point;
            }
            groups[nearest].weight += point.weight;
            for (sum, c) in groups[nearest].channels.iter_mut().zip(point.channels) {
                *sum += c * point.weight;
            }
        }
        let mut movement = 0.0;
        for (group, center) in groups.iter().zip(&mut centers) {
            if group.weight > 0.0 {
                let next = group.channels.map(|c| c / group.weight);
                movement += distance(*center, next);
                *center = next;
            }
        }
        if movement < 1.0 {
            break;
        }
    }
    let total: f64 = bins.iter().map(|p| p.weight).sum();
    let mut pairs: Vec<_> = groups.into_iter().zip(peaks).collect();
    pairs.retain(|(group, _)| group.weight > 0.0);
    pairs.sort_by(|(a, _), (b, _)| b.weight.total_cmp(&a.weight));
    let mut found: Vec<Found> = Vec::new();
    for (group, peak) in pairs {
        let share = group.weight / total;
        if share < 0.01 && !found.is_empty() {
            continue;
        }
        let color = color(peak.channels);
        match found
            .iter_mut()
            .find(|f| distance(channels(f.color), channels(color)) < 225.0)
        {
            Some(similar) => similar.share += share,
            None => found.push(Found {
                color,
                share,
                traits: traits(color),
            }),
        }
    }
    Ok(found)
}

fn traits(c: Color) -> Traits {
    let [r, g, b] = channels(c).map(|c| c / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (chroma, lightness) = (max - min, (max + min) / 2.0);
    let hue = if chroma == 0.0 {
        0.0
    } else {
        let sixth = if max == r {
            (g - b) / chroma
        } else if max == g {
            (b - r) / chroma + 2.0
        } else {
            (r - g) / chroma + 4.0
        };
        (sixth * 60.0 + 360.0) % 360.0
    };
    Traits {
        hue,
        chroma,
        lightness,
        saturation: match chroma == 0.0 {
            true => 0.0,
            false => chroma / (1.0 - (2.0 * lightness - 1.0).abs()),
        },
    }
}

fn hue_distance(a: f64, b: f64) -> f64 {
    (a - b).abs().min(360.0 - (a - b).abs())
}

struct Roles {
    surface: usize,
    primary: usize,
    secondary: usize,
    tertiary: usize,
}

impl Roles {
    /// Coverage chooses the foundation, and distance between colours the accents.
    fn suggest(colors: &[Found]) -> Self {
        let all = || 0..colors.len();
        let t = |i: usize| colors[i].traits;
        let colorful: Vec<usize> = all().filter(|i| t(*i).chroma > 0.08).collect();
        let page = page(colors);
        let surface = page.map(|(index, _)| index).unwrap_or_else(|| {
            let candidates = match colorful.is_empty() {
                true => all().collect(),
                false => colorful,
            };
            best(candidates, |i| {
                let family: f64 = colors
                    .iter()
                    .enumerate()
                    .map(|(j, c)| {
                        let near = if c.traits.chroma > 0.08 {
                            (1.0 - hue_distance(t(i).hue, c.traits.hue) / 40.0).max(0.0)
                        } else if i == j {
                            1.0
                        } else {
                            0.0
                        };
                        c.share * near
                    })
                    .sum();
                colors[i].share.max(family) * (0.15 + t(i).chroma)
            })
            .expect("there is a colour")
        });
        let salience = |i: usize| {
            let legible = page.map_or(1.0, |(page, _)| {
                (colors[i].color.contrast(colors[page].color) / 4.5)
                    .min(1.0)
                    .powi(2)
            });
            (0.025 + t(i).chroma) * colors[i].share.powf(0.25) * legible
        };
        let difference = |i: usize, j: usize| {
            let (a, b) = (t(i), t(j));
            0.1 + (hue_distance(a.hue, b.hue) * std::f64::consts::PI / 360.0).sin()
                * (a.chroma * 5.0).min(b.chroma * 5.0).min(1.0)
                + (a.lightness - b.lightness).abs() * 0.35
        };
        let primary =
            best(all(), |i| salience(i) * difference(i, surface)).expect("there is a colour");
        let secondary = best(all().filter(|i| *i != primary), |i| {
            salience(i) * difference(i, primary)
        })
        .unwrap_or(primary);
        let rest = all().filter(|i| *i != primary && *i != secondary);
        let tertiary = best(rest, |i| {
            salience(i) * difference(i, primary).min(difference(i, secondary))
        })
        .unwrap_or(secondary);
        Self {
            surface,
            primary,
            secondary,
            tertiary,
        }
    }
}

/// A screenshot's page: one flat colour over most of it that could carry text.
fn page(colors: &[Found]) -> Option<(usize, Appearance)> {
    let index = best(0..colors.len(), |i| colors[i].share)?;
    let page = colors[index].color;
    let coverage: f64 = colors
        .iter()
        .filter(|c| c.color.contrast(page) < 1.2)
        .map(|c| c.share)
        .sum();
    if coverage < 0.3 {
        None
    } else if page.contrast(WHITE) >= 7.0 {
        Some((index, Appearance::Dark))
    } else if page.contrast(BLACK) >= 12.0 {
        Some((index, Appearance::Light))
    } else {
        None
    }
}

/// A screenshot's own page, panels and text, for the appearance it was made in.
struct Literal {
    background: Color,
    surface: Color,
    foreground: Option<Color>,
    muted: Option<Color>,
}

fn literal(colors: &[Found], surface: usize, dark: bool) -> Option<Literal> {
    let (index, appearance) = page(colors)?;
    if index != surface || (appearance == Appearance::Dark) != dark {
        return None;
    }
    let background = colors[index].color;
    let base = colors[index].traits;
    let near = |i: &usize| {
        let t = colors[*i].traits;
        t.chroma < 0.03 || base.chroma < 0.03 || hue_distance(t.hue, base.hue) < 40.0
    };
    // A raised panel is visibly off the page but still carries its text.
    let panel = |i: &usize| {
        let (t, c) = (colors[*i].traits, colors[*i].color);
        if dark {
            t.lightness > base.lightness + 0.04
                && t.lightness <= base.lightness + 0.2
                && c.contrast(WHITE) >= 5.8
        } else {
            t.lightness < base.lightness - 0.04
                && t.lightness >= base.lightness - 0.2
                && c.contrast(BLACK) >= 12.0
        }
    };
    let raised = best((0..colors.len()).filter(near).filter(panel), |i| {
        -(colors[i].traits.lightness - base.lightness).abs()
    });
    let mut neutrals: Vec<Color> = colors
        .iter()
        .filter(|c| {
            c.traits.chroma < 0.1
                && match dark {
                    true => c.traits.lightness > base.lightness,
                    false => c.traits.lightness < base.lightness,
                }
                && c.color.contrast(background) >= 3.0
        })
        .map(|c| c.color)
        .collect();
    neutrals.sort_by(|a, b| b.contrast(background).total_cmp(&a.contrast(background)));
    let text = neutrals
        .first()
        .copied()
        .filter(|c| c.contrast(background) >= 4.5);
    Some(Literal {
        background,
        surface: match raised {
            Some(i) => colors[i].color,
            None => background.mix(if dark { WHITE } else { BLACK }, 0.06),
        },
        foreground: text,
        muted: text.and(neutrals.get(1).copied()),
    })
}

fn create(colors: &[Found], roles: &Roles, appearance: Appearance) -> Palette {
    let dark = appearance == Appearance::Dark;
    let of = |i: usize| colors[i].color;
    let (source, primary) = (of(roles.surface), of(roles.primary));
    let (secondary, tertiary) = (of(roles.secondary), of(roles.tertiary));
    let base = traits(source);
    let depth = 0.11 + base.lightness.min(0.45) * 0.25;
    let tone = |strength: f64, lightness: f64| hsl(base.hue, base.saturation * strength, lightness);
    let literal = literal(colors, roles.surface, dark);
    let (background, surface) = match &literal {
        _ if dark => {
            let background = literal.as_ref().map(|l| l.background);
            let surface = literal.as_ref().map(|l| l.surface);
            (
                readable(
                    background.unwrap_or(tone(0.86, depth)),
                    &[WHITE],
                    false,
                    7.0,
                ),
                readable(
                    surface.unwrap_or(tone(0.82, depth + 0.055)),
                    &[WHITE],
                    false,
                    5.8,
                ),
            )
        }
        Some(l) => (
            readable(l.background, &[BLACK], true, 15.0),
            readable(l.surface, &[BLACK], true, 12.0),
        ),
        None => (tone(0.55, 0.965), tone(0.62, 0.92)),
    };
    let foreground = match literal.as_ref().and_then(|l| l.foreground) {
        Some(text) => readable(text, &[background, surface], dark, 5.5),
        None => hsl(base.hue, base.saturation.min(0.6), pick(dark, 0.97, 0.1)),
    };
    let bases = [
        background,
        surface,
        background.mix(foreground, 0.07),
        surface.mix(foreground, 0.04),
    ];
    let ink = |color| readable_hue(color, &bases, dark, 4.5);
    let (accent, accent2) = (ink(primary), ink(secondary));
    let strong = pick(dark, WHITE, BLACK);
    let accent3 = ink(match roles.tertiary == roles.secondary {
        true => tertiary.mix(strong, 0.22),
        false => tertiary,
    });
    const DARK_TEXT: Color = Color::hex(0x101320);
    let on_primary = if primary.contrast(DARK_TEXT) >= 4.5 {
        DARK_TEXT
    } else if primary.contrast(WHITE) >= 4.5 {
        WHITE
    } else {
        BLACK
    };
    let overrides = [
        ("accentFill", primary),
        ("accentForeground", on_primary),
        ("accent2", accent2),
        ("accent3", accent3),
        ("focus", accent),
        ("info", accent2),
        ("selection", background.mix(foreground, 0.16)),
        ("selectionForeground", foreground),
        ("syntaxKeyword", accent),
        ("syntaxFunction", accent2),
        ("syntaxType", ink(source)),
        ("syntaxString", accent3),
        ("syntaxNumber", accent),
        ("chart1", readable_hue(primary, &bases, dark, 3.0)),
        ("chart4", ink(source)),
        ("chart5", ink(secondary.mix(strong, 0.28))),
        ("ansi4", ink(source)),
        ("ansi5", accent3),
        ("ansi6", accent2),
        ("ansi12", ink(source.mix(WHITE, 0.22))),
        ("ansi13", ink(tertiary.mix(WHITE, 0.22))),
        ("ansi14", ink(secondary.mix(WHITE, 0.22))),
    ];
    let semantic = |hue: f64, fallback: u32| {
        let near = (0..colors.len()).filter(|i| {
            let t = colors[*i].traits;
            t.chroma > 0.1 && hue_distance(t.hue, hue) < 25.0
        });
        let found = best(near, |i| -hue_distance(colors[i].traits.hue, hue));
        ink(found.map_or(Color::hex(fallback), of))
    };
    let quiet = ink(literal
        .as_ref()
        .and_then(|l| l.muted)
        .unwrap_or(foreground.mix(background, 0.46)));
    Palette {
        background,
        surface,
        foreground,
        accent,
        // Quiet text stays dimmer than body text, even once it can be read.
        muted: match quiet.contrast(background) < foreground.contrast(background) {
            true => quiet,
            false => foreground.mix(background, 0.2),
        },
        success: semantic(145.0, pick(dark, 0x63ce9b, 0x24704d)),
        warning: semantic(48.0, pick(dark, 0xe6bd71, 0x886014)),
        error: semantic(0.0, pick(dark, 0xed8a96, 0xad3548)),
        overrides: BTreeMap::from(overrides.map(|(name, color)| (name.to_owned(), color))),
    }
}

/// Moves a colour's lightness until it can be read, so vivid ones stay vivid.
fn readable_hue(color: Color, on: &[Color], lighter: bool, minimum: f64) -> Color {
    let reads = |c: &Color| on.iter().all(|bg| c.contrast(*bg) >= minimum);
    let t = traits(color);
    if reads(&color) {
        return color;
    }
    // The hue of a near-grey is noise, and lifting it would make it vivid.
    if t.chroma < 0.05 {
        return readable(color, on, lighter, minimum);
    }
    let target = if lighter { 0.97 } else { 0.04 };
    (1..=100)
        .map(|step| {
            let lightness = t.lightness + (target - t.lightness) * f64::from(step) / 100.0;
            hsl(t.hue, t.saturation, lightness)
        })
        .find(reads)
        .unwrap_or_else(|| readable(color, on, lighter, minimum))
}

fn readable(color: Color, on: &[Color], lighter: bool, minimum: f64) -> Color {
    let end = if lighter { WHITE } else { BLACK };
    (0..=100)
        .map(|step| color.mix(end, f64::from(step) / 100.0))
        .find(|c| on.iter().all(|bg| c.contrast(*bg) >= minimum))
        .unwrap_or(end)
}

fn hsl(hue: f64, saturation: f64, lightness: f64) -> Color {
    let a = saturation * lightness.min(1.0 - lightness);
    color([0.0, 8.0, 4.0].map(|n| {
        let k = (n + hue.rem_euclid(360.0) / 30.0) % 12.0;
        255.0 * (lightness - a * (k - 3.0).min(9.0 - k).min(1.0).max(-1.0))
    }))
}

fn pick<T>(dark: bool, on_dark: T, on_light: T) -> T {
    if dark { on_dark } else { on_light }
}
