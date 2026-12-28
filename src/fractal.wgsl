// Runs on the GPU. vs_main places one big triangle; fs_main colors every pixel.

struct Uniforms {
    center: vec2f,
    half_size: vec2f,
    max_iterations: u32,
    color_shift: f32,
    color_spread: f32,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VertexOutput {
    // Where the corner lands on the canvas. Edges are at -1 and 1.
    @builtin(position) position: vec4f,
    // The fractal point there. The GPU blends this between corners for us.
    @location(0) point: vec2f,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    // Corners (-1,-1), (3,-1), (-1,3): the canvas fits inside, the rest is cut off.
    let corner = vec2f(
        f32(index == 1u) * 4.0 - 1.0,
        f32(index == 2u) * 4.0 - 1.0,
    );

    var out: VertexOutput;
    out.position = vec4f(corner, 0.0, 1.0);
    out.point = u.center + corner * u.half_size;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
    let c = in.point;
    var z = vec2f(0.0);

    for (var i = 0u; i < u.max_iterations; i++) {
        // z = z * z + c, written out for complex numbers.
        z = vec2f(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + c;

        let distance_squared = dot(z, z);
        if distance_squared > 256.0 {
            // Escaped. The log terms add a fraction to the step count,
            // which turns hard color bands into a smooth blend.
            let steps = f32(i) + 1.0 - log2(0.5 * log2(distance_squared));
            return vec4f(palette(steps * u.color_spread + u.color_shift), 1.0);
        }
    }

    // Never escaped: inside the set.
    return vec4f(0.0, 0.0, 0.0, 1.0);
}

// Three cosine waves, slightly out of step, for red, green and blue.
fn palette(t: f32) -> vec3f {
    let turn = 6.28318;
    return 0.5 + 0.5 * cos(turn * (t + vec3f(0.0, 0.1, 0.2)));
}
