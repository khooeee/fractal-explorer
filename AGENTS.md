# Fractal Explorer

A learning project. Prefer plain, readable code over clever or general code.

Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`

## Code map

- `src/main.rs`: opens the window
- `src/app.rs`: app state and layout
- `src/controls.rs`: the left panel
- `src/settings.rs`: what the sliders change
- `src/canvas.rs`: mouse input and the drawing area
- `src/view.rs`: position and zoom math
- `src/gpu.rs`: wgpu setup and drawing
- `src/fractal.wgsl`: the shader that computes and colors the fractal
