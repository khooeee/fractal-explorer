//! Everything wgpu: sets up the shader once, then sends it fresh numbers and draws.

use bytemuck::{Pod, Zeroable};
use eframe::{
    egui::{PaintCallbackInfo, Vec2},
    egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor},
    wgpu,
};

use crate::{settings::Settings, view::View};

const SHADER: &str = include_str!("fractal.wgsl");

/// The numbers we send to the shader each frame.
/// Must match `Uniforms` in fractal.wgsl: same fields, same order, same sizes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Uniforms {
    center: [f32; 2],
    half_size: [f32; 2],
    max_iterations: u32,
    color_shift: f32,
    color_spread: f32,
    /// The GPU rounds this struct up to a multiple of 8 bytes, so we do too.
    _padding: u32,
}

impl Uniforms {
    pub fn new(view: &View, settings: &Settings, canvas: Vec2) -> Self {
        Self {
            center: view.center.map(|n| n as f32),
            half_size: view.half_size(canvas).map(|n| n as f32),
            max_iterations: settings.max_iterations,
            color_shift: settings.color_shift,
            color_spread: settings.color_spread,
            _padding: 0,
        }
    }
}

/// GPU objects we make once and reuse for every frame.
struct FractalGpu {
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// Builds the GPU objects and stores them where the paint callback can find them.
pub fn init(render_state: &RenderState) {
    let device = &render_state.device;

    // 1. Compile the shader.
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("fractal shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });

    // 2. The pipeline: which shader functions to run, and what they draw onto.
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("fractal pipeline"),
        layout: None, // Work it out from the shader.
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(render_state.target_format.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });

    // 3. A small block of GPU memory for the uniforms.
    let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fractal uniforms"),
        size: size_of::<Uniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    // 4. The bind group plugs that memory into `@group(0) @binding(0)`.
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("fractal bind group"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });

    render_state
        .renderer
        .write()
        .callback_resources
        .insert(FractalGpu {
            pipeline,
            uniform_buffer,
            bind_group,
        });
}

impl CallbackTrait for Uniforms {
    /// Before drawing: copy this frame's numbers to the GPU.
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let gpu: &FractalGpu = resources.get().expect("gpu::init runs at startup");
        queue.write_buffer(&gpu.uniform_buffer, 0, bytemuck::bytes_of(self));
        Vec::new()
    }

    /// Drawing: one triangle, big enough to cover the canvas.
    fn paint(
        &self,
        _info: PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let gpu: &FractalGpu = resources.get().expect("gpu::init runs at startup");
        render_pass.set_pipeline(&gpu.pipeline);
        render_pass.set_bind_group(0, &gpu.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shader mistakes normally show up only when the app starts. Catch them here.
    #[test]
    fn shader_is_valid_and_matches_uniforms() {
        let module = naga::front::wgsl::parse_str(SHADER)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADER)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader should validate");

        let (_, shader_uniforms) = module
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some("Uniforms"))
            .expect("shader should define Uniforms");
        let naga::TypeInner::Struct { span, .. } = shader_uniforms.inner else {
            panic!("Uniforms should be a struct");
        };
        assert_eq!(span as usize, size_of::<Uniforms>());
    }
}
