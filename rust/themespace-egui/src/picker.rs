//! Choosing a colour by eye. egui's own picker adds a row of numbers the panel
//! already has as a code beside it.
use egui::{
    Color32, Id, Mesh, Pos2, Rect, Role as Kind, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo,
    ecolor::Hsva, lerp, pos2, remap_clamp, vec2,
};

const WIDTH: f32 = 208.0;

/// Shades of one hue, and the hues below. Returns a newly chosen colour.
pub(crate) fn show(ui: &mut Ui, id: Id, color: Color32) -> Option<Color32> {
    // Greys have no hue and black no shade, so what was chosen is remembered.
    let before = ui.data(|d| d.get_temp::<Hsva>(id));
    let mut now = match before {
        Some(before) if Color32::from(before) == color => before,
        _ => Hsva::from(color),
    };
    ui.spacing_mut().item_spacing.y = 10.0;

    let (area, shades) = ui.allocate_exact_size(vec2(WIDTH, 150.0), Sense::click_and_drag());
    shades.widget_info(|| WidgetInfo::labeled(Kind::ColorWell, true, "Shade"));
    if let Some(at) = shades.interact_pointer_pos() {
        now.s = remap_clamp(at.x, area.x_range(), 0.0..=1.0);
        now.v = remap_clamp(at.y, area.y_range(), 1.0..=0.0);
    }
    paint(ui, area, 24, 24, |x, y| Hsva::new(now.h, x, 1.0 - y, 1.0));
    let spot = pos2(
        lerp(area.x_range(), now.s),
        lerp(area.y_range(), 1.0 - now.v),
    );
    handle(ui, spot, now.into());

    let (area, hues) = ui.allocate_exact_size(vec2(WIDTH, 14.0), Sense::click_and_drag());
    hues.widget_info(|| WidgetInfo::labeled(Kind::ColorWell, true, "Hue"));
    if let Some(at) = hues.interact_pointer_pos() {
        // The end is red again, like the start.
        now.h = remap_clamp(at.x, area.x_range(), 0.0..=0.999);
    }
    paint(ui, area, 36, 1, |x, _| Hsva::new(x, 1.0, 1.0, 1.0));
    let spot = pos2(lerp(area.x_range(), now.h), area.center().y);
    handle(ui, spot, Hsva::new(now.h, 1.0, 1.0, 1.0).into());

    ui.data_mut(|d| d.insert_temp(id, now));
    let touched = shades
        .interact_pointer_pos()
        .or(hues.interact_pointer_pos());
    let chosen = Color32::from(now);
    (touched.is_some() && chosen != color).then_some(chosen)
}

fn paint(ui: &Ui, area: Rect, across: u32, down: u32, color: impl Fn(f32, f32) -> Hsva) {
    let mut mesh = Mesh::default();
    for row in 0..=down {
        for column in 0..=across {
            let (x, y) = (column as f32 / across as f32, row as f32 / down as f32);
            let at = pos2(lerp(area.x_range(), x), lerp(area.y_range(), y));
            mesh.colored_vertex(at, color(x, y).into());
            if row < down && column < across {
                let here = row * (across + 1) + column;
                let below = here + across + 1;
                mesh.add_triangle(here, here + 1, below);
                mesh.add_triangle(here + 1, below, below + 1);
            }
        }
    }
    ui.painter().add(Shape::mesh(mesh));
    let edge = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter()
        .rect_stroke(area, 0.0, edge, StrokeKind::Outside);
}

fn handle(ui: &Ui, at: Pos2, color: Color32) {
    let dark = Stroke::new(1.0, Color32::from_black_alpha(140));
    ui.painter().circle(at, 8.5, color, dark);
    let white = Stroke::new(2.0, Color32::WHITE);
    ui.painter().circle_stroke(at, 7.0, white);
}
