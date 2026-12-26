//! Draws an app's logo.
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use eframe::egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, TextureHandle, TextureOptions, Ui,
    emath::GuiRounding as _, pos2,
};

use crate::{
    apps::APPS,
    logos::{self, Logo},
    system::System,
};

struct One {
    logo: Option<Logo>,
    /// By how many pixels wide.
    drawn: BTreeMap<u32, TextureHandle>,
}

struct Logos {
    system: System,
    hub: String,
    /// The program each name is for.
    programs: BTreeMap<String, String>,
    found: BTreeMap<String, One>,
}

type Shared = Arc<Mutex<Logos>>;

fn shared(ctx: &Context) -> Option<Shared> {
    ctx.data(|data| data.get_temp(Id::unique("logos")))
}

/// Says which program a name is for.
pub fn know<'a>(
    ctx: &Context,
    system: &System,
    hub: &str,
    apps: impl Iterator<Item = (&'a str, &'a str)>,
) {
    let all = shared(ctx).unwrap_or_else(|| {
        let known = APPS
            .iter()
            .map(|app| (app.name.to_owned(), app.id.to_owned()));
        let new = Shared::new(Mutex::new(Logos {
            system: system.clone(),
            hub: hub.to_owned(),
            programs: known.collect(),
            found: BTreeMap::new(),
        }));
        ctx.data_mut(|data| data.insert_temp(Id::unique("logos"), new.clone()));
        new
    });
    let mut all = all.lock().expect("nothing in it panics");
    for (program, name) in apps {
        if all.programs.get(name).is_none_or(|known| known != program) {
            all.programs.insert(name.to_owned(), program.to_owned());
        }
    }
}

/// Looks again for those that had none: it may be installed by now.
pub fn again(ctx: &Context) {
    if let Some(all) = shared(ctx) {
        let mut all = all.lock().expect("nothing in it panics");
        all.found.retain(|_, one| one.logo.is_some());
    }
}

/// Whether it has one.
pub fn draw(ui: &Ui, painter: &Painter, at: Rect, name: &str) -> bool {
    let ctx = ui.ctx();
    let Some(all) = shared(ctx) else {
        return false;
    };
    let mut all = all.lock().expect("nothing in it panics");
    let Logos {
        system,
        hub,
        programs,
        found,
    } = &mut *all;
    let Some(program) = programs.get(name) else {
        return false;
    };
    let one = found.entry(program.clone()).or_insert_with(|| One {
        logo: if program == hub {
            logos::hub()
        } else {
            logos::find(system, program)
        },
        drawn: BTreeMap::new(),
    });
    let Some(logo) = &one.logo else {
        return false;
    };
    let at = at.round_to_pixels(ctx.pixels_per_point());
    let size = ((at.width() * ctx.pixels_per_point()).round() as u32).max(1);
    let texture = one.drawn.entry(size).or_insert_with(|| {
        let side = size as usize;
        let image = ColorImage::from_rgba_premultiplied([side, side], &logo.at(size));
        ctx.load_texture(program.as_str(), image, TextureOptions::LINEAR)
    });
    let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    painter.image(texture.id(), at, whole, Color32::WHITE);
    true
}
