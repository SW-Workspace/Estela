use crate::{limits::CHANNELS, Error, Result};

/// A sampled sRGB texture that is recreated only when its size changes.
pub struct TextureSlot {
    label: &'static str,
    texture: Option<wgpu::Texture>,
    bind_group: Option<wgpu::BindGroup>,
    size: (u32, u32),
}

impl TextureSlot {
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            texture: None,
            bind_group: None,
            size: (0, 0),
        }
    }

    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        rgba: &[u8],
        size: (u32, u32),
    ) -> Result<()> {
        let expected = size.0 as usize * size.1 as usize * CHANNELS as usize;
        if size.0 == 0 || size.1 == 0 || rgba.len() != expected {
            return Err(Error::InvalidInput(self.label));
        }
        if self.size != size || self.texture.is_none() {
            self.create(device, layout, sampler, size);
        }
        let texture = self
            .texture
            .as_ref()
            .ok_or(Error::InvalidInput(self.label))?;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.0 * CHANNELS),
                rows_per_image: Some(size.1),
            },
            extent(size),
        );
        Ok(())
    }

    pub fn bind_group(&self) -> Option<&wgpu::BindGroup> {
        self.bind_group.as_ref()
    }

    fn create(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        size: (u32, u32),
    ) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(self.label),
            size: extent(size),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(self.label),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        }));
        self.texture = Some(texture);
        self.size = size;
    }
}

pub fn extent(size: (u32, u32)) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: size.0,
        height: size.1,
        depth_or_array_layers: 1,
    }
}
