//! Short offscreen batches using the real pipeline. Mapping the result
//! waits for completion without depending on the browser's repaint loop.
use super::Renderer;
use futures_channel::oneshot;
use wasm_bindgen::prelude::*;
use wgpu::*;

const LIMIT: u32 = 8;
const BYTES: u64 = 16 * LIMIT as u64;

// Only the profile page requests this second pipeline. Keep its lifetime
// separate from the live scene and reuse it across both test views.
#[wasm_bindgen]
pub struct ShaderVariant(RenderPipeline);

#[wasm_bindgen]
impl Renderer {
    pub async fn variant(
        &self,
        explorer: &crate::Explorer,
        name: String,
    ) -> Result<ShaderVariant, JsValue> {
        if !crate::shader::PROFILES.contains(&name.as_str()) {
            return Err("Unknown shader profile".into());
        }
        let source = crate::shader::source(explorer, true, Some(&name));
        super::pipeline(
            &self.device,
            &self.layout,
            self.config.format,
            &name,
            source,
        )
        .await
        .map(ShaderVariant)
    }
}

#[wasm_bindgen]
pub struct FlightProbe {
    target: Texture,
    view: TextureView,
    timestamps: Option<(QuerySet, Buffer)>,
    readback: Buffer,
}

impl FlightProbe {
    pub(super) fn new(renderer: &Renderer, width: u32, height: u32) -> Self {
        let device = &renderer.device;
        let target = device.create_texture(&TextureDescriptor {
            label: Some("Flight probe"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: renderer.config.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some("Flight timings"),
                size: BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        let timestamps = device
            .features()
            .contains(Features::TIMESTAMP_QUERY)
            .then(|| {
                let queries = device.create_query_set(&QuerySetDescriptor {
                    label: Some("Flight passes"),
                    ty: QueryType::Timestamp,
                    count: 2 * LIMIT,
                });
                (
                    queries,
                    buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
                )
            });
        let readback = buffer(BufferUsages::MAP_READ | BufferUsages::COPY_DST);
        Self {
            target,
            view,
            timestamps,
            readback,
        }
    }
}

#[wasm_bindgen]
impl FlightProbe {
    /// Return pass durations in ms, or an empty array without timestamps.
    /// The caller also times the entire submission through buffer mapping.
    pub async fn batch(&mut self, renderer: &Renderer, count: u32) -> Result<Vec<f64>, JsValue> {
        self.draw(renderer, &renderer.scene, count).await
    }

    pub async fn variant_batch(
        &mut self,
        renderer: &Renderer,
        variant: &ShaderVariant,
        count: u32,
    ) -> Result<Vec<f64>, JsValue> {
        self.draw(renderer, &variant.0, count).await
    }
}

impl FlightProbe {
    async fn draw(
        &mut self,
        renderer: &Renderer,
        pipeline: &RenderPipeline,
        count: u32,
    ) -> Result<Vec<f64>, JsValue> {
        if !(1..=LIMIT).contains(&count) {
            return Err("Invalid batch size".into());
        }
        let mut encoder = renderer.device.create_command_encoder(&Default::default());
        for i in 0..count {
            let writes = self
                .timestamps
                .as_ref()
                .map(|(queries, _)| RenderPassTimestampWrites {
                    query_set: queries,
                    beginning_of_pass_write_index: Some(2 * i),
                    end_of_pass_write_index: Some(2 * i + 1),
                });
            renderer.render_pass(pipeline, &mut encoder, &self.view, writes);
            if self.timestamps.is_none() {
                // Observe a pixel from each completed pass, even when the
                // browser doesn't support timestamp queries.
                encoder.copy_texture_to_buffer(
                    self.target.as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &self.readback,
                        layout: TexelCopyBufferLayout {
                            offset: 16 * u64::from(i),
                            bytes_per_row: None,
                            rows_per_image: None,
                        },
                    },
                    Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        let bytes = 16 * u64::from(count);
        if let Some((queries, resolve)) = &self.timestamps {
            encoder.resolve_query_set(queries, 0..2 * count, resolve, 0);
            encoder.copy_buffer_to_buffer(resolve, 0, &self.readback, 0, bytes);
        }
        renderer.queue.submit([encoder.finish()]);
        let slice = self.readback.slice(..bytes);
        let (tx, rx) = oneshot::channel();
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        rx.await
            .map_err(|_| "Probe cancelled")?
            .map_err(|_| "Probe readback failed")?;
        let mut times = Vec::new();
        if self.timestamps.is_some() {
            let scale = f64::from(renderer.queue.get_timestamp_period()) / 1e6;
            for pair in slice.get_mapped_range().chunks_exact(16) {
                let begin = u64::from_le_bytes(pair[..8].try_into().unwrap());
                let end = u64::from_le_bytes(pair[8..].try_into().unwrap());
                // A zero or inverted pair can result from a clock reset.
                let ms = end.saturating_sub(begin) as f64 * scale;
                if ms > 0. && ms <= 60000. {
                    times.push(ms);
                }
            }
        }
        self.readback.unmap();
        Ok(times)
    }
}
