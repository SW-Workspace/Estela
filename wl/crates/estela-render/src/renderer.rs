use std::sync::mpsc;

use estela_model::{Backdrop, CameraShape, Point, Visibility};

use crate::{
    input::{CameraLayer, Scene},
    layout::{self, Rect},
    limits::{CHANNELS, COPY_ROW_ALIGNMENT, MAX_CANVAS_EDGE},
    passes::{
        background::BackgroundPass,
        content::{extent, TextureSlot},
        cursor,
        frame::{Fill, Quad, QuadPass},
    },
    Error, Result,
};

const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const SHADOW_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 0.45];
const SHADOW_SOFTNESS: f32 = 0.035;
const SHADOW_OFFSET: f32 = 0.35;
/// Cursor height in pixels of a 1080-line source.
const CURSOR_HEIGHT: f32 = 30.0;
const REFERENCE_LINES: f32 = 1080.0;
const ROUNDED_CAMERA_RADIUS: f32 = 0.18;
const CAMERA_SHADOW_SOFTNESS: f32 = 0.08;

/// Composes Estela frames on the GPU and reads them back as RGBA.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    sampler: wgpu::Sampler,
    background: BackgroundPass,
    quads: QuadPass,
    screen: TextureSlot,
    camera: TextureSlot,
    cursor: TextureSlot,
    cursor_size: (u32, u32),
    white: TextureSlot,
    target: Option<Target>,
    adapter: String,
}

struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    readback: wgpu::Buffer,
    size: (u32, u32),
    padded_row: u32,
}

impl Renderer {
    /// Opens a hardware adapter, falling back to the system software adapter.
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter =
            request_adapter(&instance, false).or_else(|_| request_adapter(&instance, true))?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("estela-render"),
            required_limits: limits,
            ..Default::default()
        }))
        .map_err(|error| Error::Gpu(error.to_string()))?;
        let info = adapter.get_info();
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let quads = QuadPass::new(&device, TARGET_FORMAT);
        let mut renderer = Self {
            background: BackgroundPass::new(&device, TARGET_FORMAT),
            screen: TextureSlot::new("screen"),
            camera: TextureSlot::new("camera"),
            cursor: TextureSlot::new("cursor"),
            cursor_size: (0, 0),
            white: TextureSlot::new("white"),
            target: None,
            adapter: format!("{} ({:?})", info.name, info.backend),
            quads,
            sampler,
            device,
            queue,
        };
        renderer.upload_constants()?;
        Ok(renderer)
    }

    /// Describes the selected GPU for diagnostics.
    pub fn adapter(&self) -> &str {
        &self.adapter
    }

    pub fn render(&mut self, scene: &Scene<'_>) -> Result<Vec<u8>> {
        let canvas = scene.canvas;
        if canvas.0 == 0
            || canvas.1 == 0
            || canvas.0 > MAX_CANVAS_EDGE
            || canvas.1 > MAX_CANVAS_EDGE
        {
            return Err(Error::InvalidInput("canvas size"));
        }
        self.prepare_target(canvas);
        self.upload_layers(scene)?;
        let quads = self.layers(scene);
        let target = self.target.as_ref().ok_or(Error::InvalidInput("target"))?;
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("compose"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Backdrop::Gradient(gradient) = scene.style.backdrop {
                self.background
                    .draw(&self.queue, &mut pass, gradient.stops(), canvas);
            }
            let bound = self.bind(&quads)?;
            self.quads.draw(&self.queue, &mut pass, &bound, canvas)?;
        }
        copy_to_readback(&mut encoder, target);
        self.queue.submit([encoder.finish()]);
        self.read(target)
    }

    fn upload_constants(&mut self) -> Result<()> {
        let layout = &self.quads.texture_layout;
        let (rgba, size) = cursor::rasterize();
        self.cursor_size = size;
        self.cursor.upload(
            &self.device,
            &self.queue,
            layout,
            &self.sampler,
            &rgba,
            size,
        )?;
        self.white.upload(
            &self.device,
            &self.queue,
            layout,
            &self.sampler,
            &[255; CHANNELS as usize],
            (1, 1),
        )
    }

    fn upload_layers(&mut self, scene: &Scene<'_>) -> Result<()> {
        let layout = &self.quads.texture_layout;
        let screen = scene.screen;
        self.screen.upload(
            &self.device,
            &self.queue,
            layout,
            &self.sampler,
            screen.rgba,
            screen.size,
        )?;
        if let Some(camera) = visible_camera(scene) {
            let image = camera.image;
            self.camera.upload(
                &self.device,
                &self.queue,
                layout,
                &self.sampler,
                image.rgba,
                image.size,
            )?;
        }
        Ok(())
    }

    fn layers(&self, scene: &Scene<'_>) -> Vec<(Quad, Layer)> {
        let content = layout::content_rect(scene.canvas, scene.screen.size, &scene.style);
        let radius = layout::content_radius(&scene.style, &content);
        let mut quads = Vec::new();
        if matches!(scene.style.backdrop, Backdrop::Gradient(_)) {
            quads.push((shadow(content, radius, content.height), Layer::White));
        }
        let uv = view_uv(scene);
        quads.push((
            Quad {
                rect: content,
                fill: Fill::Texture { uv },
                radius,
                softness: 0.0,
                opacity: 1.0,
                clip: None,
            },
            Layer::Screen,
        ));
        if let Some(point) = scene.cursor {
            quads.push((self.cursor_quad(scene, content, uv, point), Layer::Cursor));
        }
        if let Some(camera) = visible_camera(scene) {
            let rect = layout::camera_rect(scene.canvas, &camera.overlay);
            let radius = match camera.overlay.shape {
                CameraShape::Circle => rect.width / 2.0,
                CameraShape::Rounded => rect.width * ROUNDED_CAMERA_RADIUS,
            };
            let mut camera_shadow = shadow(rect, radius, rect.height);
            camera_shadow.softness = rect.height * CAMERA_SHADOW_SOFTNESS;
            quads.push((camera_shadow, Layer::White));
            quads.push((
                Quad {
                    rect,
                    fill: Fill::Texture {
                        uv: cover_uv(camera.image.size),
                    },
                    radius,
                    softness: 0.0,
                    opacity: 1.0,
                    clip: None,
                },
                Layer::Camera,
            ));
        }
        quads
    }

    fn cursor_quad(&self, scene: &Scene<'_>, content: Rect, uv: [f32; 4], point: Point) -> Quad {
        let source = scene.screen.size;
        let u = (point.x as f32 / source.0 as f32 - uv[0]) / (uv[2] - uv[0]);
        let v = (point.y as f32 / source.1 as f32 - uv[1]) / (uv[3] - uv[1]);
        let source_scale = (source.1 as f32 / REFERENCE_LINES).max(1.0);
        let pixels_per_source = content.width / source.0 as f32 * scene.view.scale as f32;
        let height = CURSOR_HEIGHT * source_scale * pixels_per_source;
        let width = height * self.cursor_size.0 as f32 / self.cursor_size.1 as f32;
        Quad {
            rect: Rect {
                x: content.x + u * content.width,
                y: content.y + v * content.height,
                width,
                height,
            },
            fill: Fill::Texture {
                uv: [0.0, 0.0, 1.0, 1.0],
            },
            radius: 0.0,
            softness: 0.0,
            opacity: 1.0,
            clip: Some(content),
        }
    }

    fn bind<'a>(&'a self, quads: &[(Quad, Layer)]) -> Result<Vec<(Quad, &'a wgpu::BindGroup)>> {
        quads
            .iter()
            .map(|(quad, layer)| {
                let slot = match layer {
                    Layer::Screen => &self.screen,
                    Layer::Camera => &self.camera,
                    Layer::Cursor => &self.cursor,
                    Layer::White => &self.white,
                };
                let group = slot.bind_group().ok_or(Error::InvalidInput("texture"))?;
                Ok((*quad, group))
            })
            .collect()
    }

    fn prepare_target(&mut self, size: (u32, u32)) {
        if self
            .target
            .as_ref()
            .is_some_and(|target| target.size == size)
        {
            return;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("canvas"),
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let padded_row = (size.0 * CHANNELS).next_multiple_of(COPY_ROW_ALIGNMENT);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(padded_row) * u64::from(size.1),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        self.target = Some(Target {
            view: texture.create_view(&Default::default()),
            texture,
            readback,
            size,
            padded_row,
        });
    }

    fn read(&self, target: &Target) -> Result<Vec<u8>> {
        let slice = target.readback.slice(..);
        let (sender, receiver) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| Error::Gpu(error.to_string()))?;
        receiver
            .recv()
            .map_err(|error| Error::Gpu(error.to_string()))?
            .map_err(|error| Error::Gpu(error.to_string()))?;
        let row = (target.size.0 * CHANNELS) as usize;
        let mut rgba = Vec::with_capacity(row * target.size.1 as usize);
        {
            let mapped = slice.get_mapped_range();
            for line in mapped.chunks_exact(target.padded_row as usize) {
                rgba.extend_from_slice(&line[..row]);
            }
        }
        target.readback.unmap();
        Ok(rgba)
    }
}

#[derive(Debug, Clone, Copy)]
enum Layer {
    Screen,
    Camera,
    Cursor,
    White,
}

fn request_adapter(instance: &wgpu::Instance, fallback: bool) -> Result<wgpu::Adapter> {
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: fallback,
        compatible_surface: None,
    }))
    .map_err(|error| Error::Gpu(error.to_string()))
}

fn visible_camera<'a>(scene: &Scene<'a>) -> Option<CameraLayer<'a>> {
    scene
        .camera
        .filter(|camera| camera.overlay.visibility == Visibility::Visible)
}

fn shadow(rect: Rect, radius: f32, reference: f32) -> Quad {
    let softness = reference * SHADOW_SOFTNESS;
    Quad {
        rect: Rect {
            y: rect.y + softness * SHADOW_OFFSET,
            ..rect
        },
        fill: Fill::Solid(SHADOW_COLOR),
        radius,
        softness,
        opacity: 1.0,
        clip: None,
    }
}

/// Maps the zoom view to the visible source region in texture coordinates.
fn view_uv(scene: &Scene<'_>) -> [f32; 4] {
    let (width, height) = (scene.screen.size.0 as f64, scene.screen.size.1 as f64);
    let scale = scene.view.scale.max(1.0);
    let left = (scene.view.x - width / scale / 2.0) / width;
    let top = (scene.view.y - height / scale / 2.0) / height;
    let left = left.clamp(0.0, 1.0 - 1.0 / scale);
    let top = top.clamp(0.0, 1.0 - 1.0 / scale);
    [
        left as f32,
        top as f32,
        (left + 1.0 / scale) as f32,
        (top + 1.0 / scale) as f32,
    ]
}

/// Crops the camera image to fill a square without stretching.
fn cover_uv(size: (u32, u32)) -> [f32; 4] {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    if aspect >= 1.0 {
        let width = 1.0 / aspect;
        [(1.0 - width) / 2.0, 0.0, (1.0 + width) / 2.0, 1.0]
    } else {
        let height = aspect;
        [0.0, (1.0 - height) / 2.0, 1.0, (1.0 + height) / 2.0]
    }
}

fn copy_to_readback(encoder: &mut wgpu::CommandEncoder, target: &Target) {
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &target.readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(target.padded_row),
                rows_per_image: Some(target.size.1),
            },
        },
        extent(target.size),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_cover_crops_the_long_side() {
        assert_eq!(cover_uv((200, 100)), [0.25, 0.0, 0.75, 1.0]);
        assert_eq!(cover_uv((100, 200)), [0.0, 0.25, 1.0, 0.75]);
    }
}
