//! Some software WebGPU adapters can render to textures but cannot present
//! a browser swapchain. Read a single outstanding frame into a 2D canvas.
//! Hardware adapters never create these resources or copy any pixels.
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::Clamped;
use web_sys::{CanvasRenderingContext2d, ImageData};
use wgpu::*;

pub struct Readback {
    pub texture: Texture,
    pub pending: Rc<Cell<bool>>,
    context: CanvasRenderingContext2d,
    buffer: Buffer,
    stride: u32,
}

impl Readback {
    pub fn new(
        device: &Device,
        config: &SurfaceConfiguration,
        context: CanvasRenderingContext2d,
    ) -> Self {
        let size = Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Software presentation"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let stride = (4 * size.width).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Software readback"),
            size: u64::from(stride) * u64::from(size.height),
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            texture,
            context,
            buffer,
            stride,
            pending: Rc::new(Cell::new(false)),
        }
    }

    pub fn resize(&mut self, device: &Device, config: &SurfaceConfiguration) {
        *self = Self::new(device, config, self.context.clone());
    }

    pub fn copy(&self, encoder: &mut CommandEncoder) {
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            self.texture.size(),
        );
    }

    pub fn present(&self) {
        self.pending.set(true);
        let (busy, context, buffer) = (
            self.pending.clone(),
            self.context.clone(),
            self.buffer.clone(),
        );
        let (size, stride) = (self.texture.size(), self.stride);
        self.buffer
            .slice(..)
            .map_async(MapMode::Read, move |result| {
                busy.set(false);
                if result.is_err() {
                    return;
                }
                // Pad the image to the row pitch and let the canvas clip it.
                // Retain the old frame until its replacement has arrived.
                let image = ImageData::new_with_u8_clamped_array_and_sh(
                    Clamped(&buffer.slice(..).get_mapped_range()),
                    stride / 4,
                    size.height,
                );
                buffer.unmap();
                if let (Ok(image), Some(canvas)) = (image, context.canvas()) {
                    if canvas.width() != size.width || canvas.height() != size.height {
                        canvas.set_width(size.width);
                        canvas.set_height(size.height);
                    }
                    let _ = context.put_image_data(&image, 0., 0.);
                }
            });
    }
}
