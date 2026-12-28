//! Which part of the fractal is on screen, and the math for moving around it.

use eframe::egui::Vec2;

const START_HALF_HEIGHT: f64 = 1.25;
/// By here the GPU's 32-bit numbers are too coarse and the picture has turned to blocks.
const MIN_HALF_HEIGHT: f64 = 1e-5;
const MAX_HALF_HEIGHT: f64 = 4.0;

pub struct View {
    /// The point in the middle of the canvas: [real, imaginary].
    pub center: [f64; 2],
    /// Distance from the middle to the top edge. Smaller means zoomed in.
    half_height: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            center: [-0.6, 0.0],
            half_height: START_HALF_HEIGHT,
        }
    }
}

impl View {
    pub fn zoom(&self) -> f64 {
        START_HALF_HEIGHT / self.half_height
    }

    /// Distance from the middle to the right and top edges.
    pub fn half_size(&self, canvas: Vec2) -> [f64; 2] {
        let aspect = f64::from(canvas.x) / f64::from(canvas.y);
        [self.half_height * aspect, self.half_height]
    }

    /// Moves the picture with the mouse. `drag` is in screen points.
    pub fn pan(&mut self, drag: Vec2, canvas: Vec2) {
        let scale = self.units_per_point(canvas);
        self.center[0] -= f64::from(drag.x) * scale;
        // Screen y grows downward; imaginary numbers grow upward.
        self.center[1] += f64::from(drag.y) * scale;
    }

    /// Zooms while keeping the spot under the cursor still.
    /// `cursor` is measured from the middle of the canvas, in screen points.
    pub fn zoom_at(&mut self, cursor: Vec2, canvas: Vec2, factor: f64) {
        let before = self.units_per_point(canvas);
        self.half_height = (self.half_height / factor).clamp(MIN_HALF_HEIGHT, MAX_HALF_HEIGHT);
        let after = self.units_per_point(canvas);

        self.center[0] += f64::from(cursor.x) * (before - after);
        self.center[1] -= f64::from(cursor.y) * (before - after);
    }

    fn units_per_point(&self, canvas: Vec2) -> f64 {
        2.0 * self.half_height / f64::from(canvas.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANVAS: Vec2 = Vec2::new(800.0, 400.0);

    fn point_under(view: &View, cursor: Vec2) -> [f64; 2] {
        let scale = view.units_per_point(CANVAS);
        [
            view.center[0] + f64::from(cursor.x) * scale,
            view.center[1] - f64::from(cursor.y) * scale,
        ]
    }

    fn assert_close(a: [f64; 2], b: [f64; 2]) {
        assert!((a[0] - b[0]).abs() < 1e-12, "{a:?} != {b:?}");
        assert!((a[1] - b[1]).abs() < 1e-12, "{a:?} != {b:?}");
    }

    #[test]
    fn zoom_keeps_the_point_under_the_cursor() {
        let mut view = View::default();
        let cursor = Vec2::new(150.0, -90.0);
        let before = point_under(&view, cursor);
        view.zoom_at(cursor, CANVAS, 3.0);
        assert_close(before, point_under(&view, cursor));
        assert!((view.zoom() - 3.0).abs() < 1e-12);
    }

    #[test]
    fn hitting_the_zoom_limit_does_not_move_the_view() {
        let mut view = View::default();
        view.zoom_at(Vec2::ZERO, CANVAS, 1e12);
        let center = view.center;
        view.zoom_at(Vec2::new(150.0, -90.0), CANVAS, 2.0);
        assert_close(center, view.center);
    }

    #[test]
    fn pan_carries_the_grabbed_point_with_the_mouse() {
        let mut view = View::default();
        let grabbed = point_under(&view, Vec2::ZERO);
        let drag = Vec2::new(40.0, 25.0);
        view.pan(drag, CANVAS);
        assert_close(grabbed, point_under(&view, drag));
    }
}
