//! Finding a theme's colours in the app by pointing at it, from what GPUI drew last.
use std::collections::HashMap;

use gpui_kit::{Bounds, ContentMask, Hsla, Pixels, Point, ScaledPixels, Scene, Window, hsla, px};
use themespace::{Color, Colors, Shade, Use};

use crate::panel::solid;

/// How near a line has to be to the pointer.
const NEAR: f32 = 3.;
/// Less of a colour than this isn't what anyone is pointing at.
const FAINT: f32 = 12. / 255.;

/// Painted over the whole window, after the app and before the editor and the
/// outlines. It's far too faint to see, and tells them apart in what was drawn.
pub(crate) fn marker() -> Hsla {
    hsla(0.123, 0.456, 0.789, 0.0005)
}

/// Something in one colour, such as a word or a button's background.
struct Thing {
    rect: Bounds<Pixels>,
    shade: Option<&'static Shade>,
}

/// GPUI draws a box with a border in up to five parts, each at its own depth.
struct Part {
    area: Bounds<Pixels>,
    /// Inside this it's not on the line any more.
    hole: Option<Bounds<Pixels>>,
    depth: (u32, u8, usize),
    thing: usize,
}

/// What the app drew in the last frame.
#[derive(Default)]
pub(crate) struct Drawn {
    things: Vec<Thing>,
    parts: Vec<Part>,
}

impl Drawn {
    pub fn read(window: &Window, colors: &Colors) -> Self {
        let scene = window.rendered_scene();
        let mut reader = Reader {
            scale: window.scale_factor(),
            colors,
            shades: HashMap::new(),
            whole: HashMap::new(),
            drawn: Self::default(),
        };
        reader.read(scene);
        reader.drawn
    }

    /// The topmost thing here, and which of the theme's colours it's in.
    pub fn under(&self, at: Point<Pixels>) -> Option<(Bounds<Pixels>, Option<&'static Shade>)> {
        let here = |part: &&Part| {
            part.area.contains(&at) && !part.hole.is_some_and(|hole| hole.contains(&at))
        };
        let part = self.parts.iter().filter(here).max_by_key(|p| p.depth)?;
        let thing = &self.things[part.thing];
        Some((thing.rect, thing.shade))
    }

    /// Everything in view that's in this colour.
    pub fn uses(&self, shade: &'static Shade) -> Vec<Bounds<Pixels>> {
        let mut uses = Vec::new();
        for thing in self.things.iter().filter(|t| t.shade == Some(shade)) {
            if !uses.contains(&thing.rect) {
                uses.push(thing.rect);
            }
        }
        uses
    }
}

type Scaled = Bounds<ScaledPixels>;

struct Reader<'a> {
    scale: f32,
    colors: &'a Colors,
    shades: HashMap<(u32, Use), Option<&'static Shade>>,
    /// The thing that the parts of one box belong to.
    whole: HashMap<([u32; 4], u32, Use), usize>,
    drawn: Drawn,
}

impl Reader<'_> {
    fn read(&mut self, scene: &Scene) {
        let marker = marker();
        let Some(end) = scene
            .quads
            .iter()
            .position(|quad| quad.background.as_solid() == Some(marker))
        else {
            // The first frame after someone starts.
            return;
        };
        let depth = scene.quads[end].order;
        for (index, quad) in scene.quads[..end].iter().enumerate() {
            let seen = seen(&quad.bounds, &quad.content_mask);
            let fill = quad.background.as_solid();
            let widths = &quad.border_widths;
            let sides = [widths.top, widths.right, widths.bottom, widths.left];
            let bordered = sides.iter().any(|width| width.0 > 0.);
            // A square border is drawn as plain strips in its colour.
            let strip = !bordered && fill == Some(quad.border_color);
            let size = self.pixels(quad.bounds).size;
            let line = strip || size.width.min(size.height) <= px(2.);
            if let Some(fill) = fill {
                let how = if line { Use::Line } else { Use::Fill };
                self.add_box(quad.bounds, seen, fill, how, (quad.order, 0, index * 2));
            }
            if bordered {
                let depth = (quad.order, 0, index * 2 + 1);
                self.add_box(quad.bounds, seen, quad.border_color, Use::Line, depth);
            }
        }
        for (index, line) in scene.underlines.iter().enumerate() {
            if line.order < depth {
                let seen = seen(&line.bounds, &line.content_mask);
                let depth = (line.order, 1, index);
                self.add_box(line.bounds, seen, line.color, Use::Line, depth);
            }
        }
        let gray = scene.monochrome_sprites.iter();
        let gray = gray.map(|s| (s.order, s.bounds, &s.content_mask, s.color));
        let smooth = scene.subpixel_sprites.iter();
        let smooth = smooth.map(|s| (s.order, s.bounds, &s.content_mask, s.color));
        let letters = gray
            .chain(smooth)
            .filter(|(order, .., color)| *order < depth && color.a > FAINT)
            .map(|(order, bounds, mask, color)| Word {
                order,
                rect: self.pixels(seen(&bounds, mask)),
                color: solid(color),
            })
            .filter(|word| !word.rect.is_empty())
            .collect();
        for (index, word) in words(letters).into_iter().enumerate() {
            // An outline this close would cover the edges of words.
            let rect = word.rect.dilate(px(NEAR));
            let thing = self.thing(rect, word.color, Use::Text);
            self.drawn.parts.push(Part {
                area: rect,
                hole: None,
                depth: (word.order, 2, index),
                thing,
            });
        }
    }

    fn pixels(&self, bounds: Scaled) -> Bounds<Pixels> {
        bounds.map(|side| px(side.0 / self.scale))
    }

    fn thing(&mut self, rect: Bounds<Pixels>, color: Color, how: Use) -> usize {
        let shade = *self
            .shades
            .entry((color.to_u32(), how))
            .or_insert_with(|| self.colors.shade_of(color, how));
        self.drawn.things.push(Thing { rect, shade });
        self.drawn.things.len() - 1
    }

    /// One part of a box, or all of it.
    fn add_box(
        &mut self,
        bounds: Scaled,
        seen: Scaled,
        color: Hsla,
        how: Use,
        depth: (u32, u8, usize),
    ) {
        if color.a <= FAINT || seen.is_empty() {
            return;
        }
        let area = self.pixels(seen);
        let color = solid(color);
        let sides = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ];
        let key = (sides.map(|side| side.0.to_bits()), color.to_u32(), how);
        let thing = match self.whole.get(&key) {
            Some(&thing) => {
                let rect = &mut self.drawn.things[thing].rect;
                *rect = rect.union(&area);
                thing
            }
            None => {
                let thing = self.thing(area, color, how);
                self.whole.insert(key, thing);
                thing
            }
        };
        let (area, hole) = match how {
            Use::Line => {
                let hole = self.pixels(bounds).dilate(px(-NEAR));
                let real = hole.size.width > px(0.) && hole.size.height > px(0.);
                (area.dilate(px(NEAR)), real.then_some(hole))
            }
            _ => (area, None),
        };
        self.drawn.parts.push(Part {
            area,
            hole,
            depth,
            thing,
        });
    }
}

fn seen(bounds: &Scaled, mask: &ContentMask<ScaledPixels>) -> Scaled {
    bounds.intersect(&mask.bounds)
}

struct Word {
    order: u32,
    rect: Bounds<Pixels>,
    color: Color,
}

/// Letters side by side in one colour are one thing.
fn words(mut letters: Vec<Word>) -> Vec<Word> {
    letters.sort_by_key(|letter| letter.rect.left());
    let mut done = Vec::new();
    // Those that the next letter could still belong to.
    let mut open: Vec<Word> = Vec::new();
    for letter in letters {
        let reach = |word: &Word| word.rect.size.height.max(letter.rect.size.height);
        let left = letter.rect.left();
        done.extend(open.extract_if(.., |word| left - word.rect.right() > reach(word)));
        let same_line = |word: &&mut Word| {
            // Quotes and dots sit above or below the letters beside them.
            let slack = reach(word) * 0.125;
            word.color == letter.color
                && letter.rect.top() < word.rect.bottom() + slack
                && letter.rect.bottom() > word.rect.top() - slack
        };
        match open.iter_mut().find(same_line) {
            Some(word) => {
                word.rect = word.rect.union(&letter.rect);
                word.order = word.order.max(letter.order);
            }
            None => open.push(letter),
        }
    }
    done.extend(open);
    done
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, size};

    use super::*;

    #[test]
    fn letters_make_words_by_colour_and_line() {
        let letter = |x: f32, y: f32, tall: f32, color: u32| Word {
            order: 1,
            rect: Bounds::new(point(px(x), px(y)), size(px(6.), px(tall))),
            color: Color::hex(color),
        };
        let found = words(vec![
            // "ab c.", then the same colour far along the line.
            letter(0., 4., 6., 1),
            letter(7., 0., 10., 1),
            letter(18., 4., 6., 1),
            letter(25., 9., 1., 1),
            letter(90., 4., 6., 1),
            // Beside it in another colour, and on the next line.
            letter(32., 4., 6., 2),
            letter(0., 20., 10., 1),
        ]);
        let mut rects: Vec<_> = found
            .iter()
            .map(|w| {
                let [x, y, right] =
                    [w.rect.left(), w.rect.top(), w.rect.right()].map(|side| side / px(1.));
                (x, y, right, w.color.to_u32())
            })
            .collect();
        rects.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(
            rects,
            [
                (0., 0., 31., 1),
                (0., 20., 6., 1),
                (32., 4., 38., 2),
                (90., 4., 96., 1)
            ]
        );
    }
}
