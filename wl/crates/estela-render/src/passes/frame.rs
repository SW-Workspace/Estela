use crate::{
    layout::Rect,
    limits::{MAX_QUADS, QUAD_UNIFORM_BYTES, UNIFORM_STRIDE},
    passes::background::push_vector,
    Error, Result,
};

const MODE_TEXTURE: f32 = 0.0;
const MODE_SOLID: f32 = 1.0;
const VERTICES_PER_QUAD: u32 = 6;

#[derive(Debug, Clone, Copy)]
pub enum Fill {
    Texture {
        uv: [f32; 4],
    },
    /// A linear RGBA color.
    Solid([f32; 4]),
}

#[derive(Debug, Clone, Copy)]
pub struct Quad {
    pub rect: Rect,
    pub fill: Fill,
    pub radius: f32,
    pub softness: f32,
    pub opacity: f32,
    pub clip: Option<Rect>,
}

pub struct QuadPass {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    uniform_group: wgpu::BindGroup,
    pub texture_layout: wgpu::BindGroupLayout,
}

impl QuadPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../shaders/frame.wgsl").into()),
        });
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame uniform"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(QUAD_UNIFORM_BYTES),
                },
                count: None,
            }],
        });
        let texture_layout = texture_layout(device);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame uniform"),
            size: UNIFORM_STRIDE * MAX_QUADS,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame uniform"),
            layout: &uniform_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniform,
                    offset: 0,
                    size: wgpu::BufferSize::new(QUAD_UNIFORM_BYTES),
                }),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("frame"),
            bind_group_layouts: &[&uniform_layout, &texture_layout],
            push_constant_ranges: &[],
        });
        Self {
            pipeline: pipeline(device, &pipeline_layout, &shader, format),
            uniform,
            uniform_group,
            texture_layout,
        }
    }

    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        quads: &[(Quad, &wgpu::BindGroup)],
        canvas: (u32, u32),
    ) -> Result<()> {
        if quads.len() as u64 > MAX_QUADS {
            return Err(Error::InvalidInput("too many layers"));
        }
        let mut bytes = Vec::with_capacity((UNIFORM_STRIDE * MAX_QUADS) as usize);
        for (quad, _) in quads {
            write_quad(&mut bytes, quad, canvas);
            bytes.resize(bytes.len().next_multiple_of(UNIFORM_STRIDE as usize), 0);
        }
        queue.write_buffer(&self.uniform, 0, &bytes);
        pass.set_pipeline(&self.pipeline);
        for (index, (quad, texture)) in quads.iter().enumerate() {
            let Some((x, y, width, height)) = scissor(quad.clip, canvas) else {
                continue;
            };
            pass.set_scissor_rect(x, y, width, height);
            let offset = (index as u64 * UNIFORM_STRIDE) as u32;
            pass.set_bind_group(0, &self.uniform_group, &[offset]);
            pass.set_bind_group(1, *texture, &[]);
            pass.draw(0..VERTICES_PER_QUAD, 0..1);
        }
        pass.set_scissor_rect(0, 0, canvas.0, canvas.1);
        Ok(())
    }
}

fn write_quad(bytes: &mut Vec<u8>, quad: &Quad, canvas: (u32, u32)) {
    let (uv, color, mode) = match quad.fill {
        Fill::Texture { uv } => (uv, [0.0; 4], MODE_TEXTURE),
        Fill::Solid(color) => ([0.0, 0.0, 1.0, 1.0], color, MODE_SOLID),
    };
    let rect = quad.rect;
    push_vector(bytes, [rect.x, rect.y, rect.width, rect.height]);
    push_vector(bytes, uv);
    push_vector(bytes, color);
    push_vector(bytes, [quad.radius, quad.softness, mode, quad.opacity]);
    push_vector(bytes, [canvas.0 as f32, canvas.1 as f32, 0.0, 0.0]);
}

fn scissor(clip: Option<Rect>, canvas: (u32, u32)) -> Option<(u32, u32, u32, u32)> {
    let Some(clip) = clip else {
        return Some((0, 0, canvas.0, canvas.1));
    };
    let left = clip.x.floor().clamp(0.0, canvas.0 as f32) as u32;
    let top = clip.y.floor().clamp(0.0, canvas.1 as f32) as u32;
    let right = (clip.x + clip.width).ceil().clamp(0.0, canvas.0 as f32) as u32;
    let bottom = (clip.y + clip.height).ceil().clamp(0.0, canvas.1 as f32) as u32;
    (right > left && bottom > top).then_some((left, top, right - left, bottom - top))
}

fn texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frame texture"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

pub fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vertex_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fragment_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    })
}
