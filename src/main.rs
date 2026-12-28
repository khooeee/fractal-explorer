//! Opens the window and hands control to the app.

mod app;
mod canvas;
mod controls;
mod gpu;
mod settings;
mod view;

use app::FractalApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "Fractal Explorer",
        options,
        Box::new(|cc| Ok(Box::new(FractalApp::new(cc)))),
    )
}
