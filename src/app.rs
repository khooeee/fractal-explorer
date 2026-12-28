//! The app's state, and the layout: controls on the left, fractal on the right.

use eframe::egui;

use crate::{canvas, controls, gpu, settings::Settings, view::View};

pub struct FractalApp {
    view: View,
    settings: Settings,
}

impl FractalApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let render_state = cc
            .wgpu_render_state
            .as_ref()
            .expect("main.rs asks eframe for the wgpu renderer");
        gpu::init(render_state);

        Self {
            view: View::default(),
            settings: Settings::default(),
        }
    }
}

impl eframe::App for FractalApp {
    /// egui calls this for every frame. We describe the whole screen each time.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("controls").show(ui, |ui| {
            controls::show(ui, &mut self.view, &mut self.settings);
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                canvas::show(ui, &mut self.view, &self.settings);
            });
    }
}
