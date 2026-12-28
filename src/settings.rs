//! What the sliders change.

pub struct Settings {
    /// How many steps to try before deciding a point never escapes.
    pub max_iterations: u32,
    /// Slides every color along the palette.
    pub color_shift: f32,
    /// How quickly colors change from one step to the next.
    pub color_spread: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            max_iterations: 200,
            color_shift: 0.55,
            color_spread: 0.03,
        }
    }
}
