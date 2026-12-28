//! The fractal area: turns mouse input into movement, then asks the GPU to draw.

use eframe::{
    egui::{Sense, Ui},
    egui_wgpu,
};

use crate::{gpu::Uniforms, settings::Settings, view::View};

const SCROLL_SPEED: f64 = 0.005;

pub fn show(ui: &mut Ui, view: &mut View, settings: &Settings) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let canvas = rect.size();
    if canvas.x < 1.0 || canvas.y < 1.0 {
        return;
    }

    view.pan(response.drag_delta(), canvas);

    if let Some(cursor) = response.hover_pos() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        let factor = (f64::from(scroll) * SCROLL_SPEED).exp() * f64::from(pinch);
        view.zoom_at(cursor - rect.center(), canvas, factor);
    }

    // egui draws its own shapes; this one says "run our GPU code in this rectangle".
    let uniforms = Uniforms::new(view, settings, canvas);
    ui.painter()
        .add(egui_wgpu::Callback::new_paint_callback(rect, uniforms));
}
