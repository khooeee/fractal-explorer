//! The left panel: sliders, a reset button, and where you are.

use eframe::egui::{Slider, Ui};

use crate::{settings::Settings, view::View};

pub fn show(ui: &mut Ui, view: &mut View, settings: &mut Settings) {
    ui.heading("Fractal Explorer");
    ui.label("Drag to move. Scroll or pinch to zoom.");
    ui.separator();

    ui.add(
        Slider::new(&mut settings.max_iterations, 20..=1000)
            .logarithmic(true)
            .text("Detail"),
    );
    ui.add(Slider::new(&mut settings.color_shift, 0.0..=1.0).text("Color shift"));
    ui.add(
        Slider::new(&mut settings.color_spread, 0.002..=0.2)
            .logarithmic(true)
            .text("Color spread"),
    );
    ui.separator();

    ui.label(format!("Zoom: {:.0}x", view.zoom()));
    ui.label(format!("Real: {:.8}", view.center[0]));
    ui.label(format!("Imaginary: {:.8}", view.center[1]));

    if ui.button("Reset view").clicked() {
        *view = View::default();
    }
}
