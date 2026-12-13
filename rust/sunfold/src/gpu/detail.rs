//! One exact ray per block per refresh. Keep display pixels and geometry
//! samples on independent grids. All history stays on the GPU.
use super::{PassTimer, Renderer, BODY, COUNT, VECTORS};
use crate::{shader, Explorer};
use glam::{Quat, Vec3};
use wasm_bindgen::prelude::*;
use wgpu::*;

type Frame = [[f32; 4]; VECTORS];
const HITS: TextureFormat = TextureFormat::Rg32Uint;
const RGB: TextureFormat = TextureFormat::Rgba8Unorm;
const FLOAT: TextureFormat = TextureFormat::Rgba16Float;

#[derive(Clone, Copy)]
struct Grid {
    x: u32,
    y: u32,
    phase: u32,
}

impl Grid {
    fn new(n: u32) -> Self {
        let (x, y) = match n {
            2 => (1, 2),
            4 => (2, 2),
            6 => (2, 3),
            9 => (3, 3),
            _ => (1, 1),
        };
        Self { x, y, phase: 0 }
    }

    fn next(&mut self) -> [f32; 4] {
        let order: &[u32] = match self.x * self.y {
            2 => &[0, 1],
            4 => &[0, 3, 1, 2],
            6 => &[0, 3, 4, 1, 2, 5],
            9 => &[4, 0, 8, 2, 6, 1, 7, 3, 5],
            _ => &[0],
        };
        let i = order[self.phase as usize];
        self.phase = (self.phase + 1) % (self.x * self.y);
        [
            self.x as f32,
            self.y as f32,
            (i % self.x) as f32,
            (i / self.x) as f32,
        ]
    }
}

pub(super) struct Detail {
    geometry: RenderPipeline,
    lighting: RenderPipeline,
    resolve: RenderPipeline,
    params: Buffer,
    sampler: Sampler,
    rays: BindGroup,
    buffers: Option<Images>,
    previous: Option<Frame>,
    grid: Grid,
}
struct Images {
    stride: (u32, u32),
    hits: TextureView,
    colour: TextureView,
    motion: TextureView,
    lighting: BindGroup,
    history: [TextureView; 2],
    resolve: [BindGroup; 2],
    current: usize,
}

#[wasm_bindgen]
impl Renderer {
    pub async fn enable_detail(&mut self, explorer: &Explorer) -> Result<(), JsValue> {
        if self.detail.is_some() {
            return Ok(());
        }
        self.device.push_error_scope(ErrorFilter::Validation);
        let detail = Detail::new(self, explorer);
        if let Some(err) = self.device.pop_error_scope().await {
            return Err(err.to_string().into());
        }
        self.detail = Some(detail);
        Ok(())
    }

    /// One selects native rendering. Others specify the number of phases.
    pub fn phases(&mut self, n: u32) {
        if let Some(d) = &mut self.detail {
            if n != d.grid.x * d.grid.y {
                d.grid = Grid::new(n);
                if n == 1 {
                    d.previous = None;
                }
                if let Some(timer) = &mut self.timer {
                    timer.reset();
                }
            }
        }
    }

    pub fn forget_view(&mut self) {
        if let Some(d) = &mut self.detail {
            d.previous = None;
            d.grid.phase = 0;
        }
    }
}

impl Detail {
    pub(super) fn invalidate(&mut self) {
        self.buffers = None;
        self.previous = None;
        self.grid.phase = 0;
    }

    fn new(r: &Renderer, explorer: &Explorer) -> Self {
        let device = &r.device;
        let module = |code: String| {
            device.create_shader_module(ShaderModuleDescriptor {
                label: Some("Flight detail"),
                source: ShaderSource::Wgsl(code.into()),
            })
        };
        let flight = module(shader::samples(explorer));
        let resolve_shader = module(shader::RESOLVE.into());
        let frame = r.scene.get_bind_group_layout(0);
        let pass = |name: &str,
                    shader: &ShaderModule,
                    layouts: &[&BindGroupLayout],
                    formats: &[TextureFormat]| {
            let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: layouts,
                push_constant_ranges: &[],
            });
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&layout),
                vertex: VertexState {
                    module: shader,
                    entry_point: Some("vertex"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(FragmentState {
                    module: shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &formats
                        .iter()
                        .map(|f| Some((*f).into()))
                        .collect::<Vec<_>>(),
                }),
                depth_stencil: None,
                primitive: Default::default(),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let layout = |bindings: &[BindingType]| {
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Detail inputs"),
                entries: &bindings
                    .iter()
                    .enumerate()
                    .map(|(i, ty)| BindGroupLayoutEntry {
                        binding: i as u32,
                        visibility: ShaderStages::FRAGMENT,
                        ty: *ty,
                        count: None,
                    })
                    .collect::<Vec<_>>(),
            })
        };
        let uniform = BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let image = |sample_type| BindingType::Texture {
            sample_type,
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        };
        let float = image(TextureSampleType::Float { filterable: true });
        let lattice = layout(&[uniform]);
        let geometry = pass("geometry", &flight, &[&frame, &lattice], &[HITS]);
        let lighting = pass(
            "lighting",
            &flight,
            &[&frame, &layout(&[uniform, image(TextureSampleType::Uint)])],
            &[RGB, FLOAT],
        );
        let resolve = pass(
            "resolve",
            &resolve_shader,
            &[&layout(&[
                uniform,
                float,
                float,
                float,
                BindingType::Sampler(SamplerBindingType::Filtering),
            ])],
            &[r.config.format, FLOAT],
        );
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let params = device.create_buffer(&BufferDescriptor {
            label: Some("Prior pose"),
            size: 16 * 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let rays = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &lattice,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        Self {
            geometry,
            lighting,
            resolve,
            params,
            sampler,
            rays,
            buffers: None,
            previous: None,
            grid: Grid::new(1),
        }
    }

    fn images(&mut self, device: &Device, w: u32, h: u32) -> Images {
        let image = |format, width, height| {
            device
                .create_texture(&TextureDescriptor {
                    label: Some("Flight detail"),
                    size: Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let small = |format| image(format, w.div_ceil(self.grid.x), h.div_ceil(self.grid.y));
        let hits = small(HITS);
        let colour = small(RGB);
        let motion = small(FLOAT);
        // A budget change replaces only the small attachments. Reuse
        // both display-sized images and preserve their read/write order.
        let (history, current) = match self.buffers.take() {
            Some(b) => (b.history, b.current),
            None => ([image(FLOAT, w, h), image(FLOAT, w, h)], 0),
        };
        let group = |layout: &BindGroupLayout, resources: &[BindingResource]| {
            device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout,
                entries: &resources
                    .iter()
                    .enumerate()
                    .map(|(i, b)| BindGroupEntry {
                        binding: i as u32,
                        resource: b.clone(),
                    })
                    .collect::<Vec<_>>(),
            })
        };
        use BindingResource::TextureView as tex;
        let lighting = group(
            &self.lighting.get_bind_group_layout(1),
            &[self.params.as_entire_binding(), tex(&hits)],
        );
        let resolve = std::array::from_fn(|i| {
            group(
                &self.resolve.get_bind_group_layout(0),
                &[
                    self.params.as_entire_binding(),
                    tex(&colour),
                    tex(&motion),
                    tex(&history[1 - i]),
                    BindingResource::Sampler(&self.sampler),
                ],
            )
        });
        Images {
            stride: (self.grid.x, self.grid.y),
            hits,
            colour,
            motion,
            lighting,
            history,
            resolve,
            current,
        }
    }

    fn parameters(&mut self, w: u32, h: u32, frame: &Frame) -> [[f32; 4]; 16] {
        let mut p = [[0.; 4]; 16];
        let old = self.previous.as_ref().unwrap_or(frame);
        let xyz = |v: &[f32; 4]| Vec3::new(v[0], v[1], v[2]);
        let delta = |i: usize| (xyz(&old[i]) - xyz(&frame[i])).extend(0.).to_array();
        let valid = self.previous.is_some()
            && xyz(&old[3]).dot(xyz(&frame[3])) > 0.95
            && xyz(&old[2]).dot(xyz(&frame[2])) > 0.95
            && old[4][3] == frame[4][3]
            && xyz(&delta(VECTORS - 3)).length_squared() < 4.;
        if !valid {
            self.grid.phase = 0
        }
        p[0] = self.grid.next();
        p[1] = [w as f32, h as f32, if valid { 1. } else { 0. }, 0.];
        // The edges of moving vents have no rigid-body reprojection.
        // Clip stale colour even when the solar camera is stationary.
        if frame[VECTORS - 3][3] > 0.
            && xyz(&frame[VECTORS - 3]).length_squared() < 400.
            && frame[super::CRACKS..VECTORS - 3] != old[super::CRACKS..VECTORS - 3]
        {
            p[1][3] = 1.;
        }
        // Sand uses the second island's scale parameter as its wind clock.
        // Survey and the other galleries never change it in flight.
        let sand = 7 + BODY;
        if xyz(&frame[sand]).length_squared() < 144. && frame[sand + 5] != old[sand + 5] {
            p[1][3] = 1.;
        }
        p[2..5].copy_from_slice(&old[1..4]);
        p[4][3] = old[0][3];
        let q = |a: &Frame| Quat::from_array(a[VECTORS - 2]);
        p[5] = (q(old).conjugate() * q(frame)).to_array();
        for i in 0..COUNT {
            p[6 + i] = delta(7 + i * BODY);
        }
        p[6 + COUNT] = old[4];
        p[6 + COUNT + 2] = delta(VECTORS - 3);
        // Resolve hull coverage and rotation at the exact output pixel,
        // independent of which subpixel ran the material shader.
        let camera = |a: &Frame| {
            Quat::from_mat3(&glam::Mat3::from_cols(xyz(&a[1]), xyz(&a[2]), -xyz(&a[3]))).normalize()
        };
        let current = camera(frame);
        let prior = camera(old).conjugate();
        p[13] = (current.conjugate() * xyz(&frame[4]))
            .extend(frame[4][3])
            .to_array();
        p[14] = (prior * xyz(&old[4])).extend(old[4][3]).to_array();
        p[15] = (prior * Quat::from_array(p[5]) * current).to_array();
        self.previous = Some(*frame);
        p
    }
}

impl Renderer {
    pub(super) fn detail_passes(
        &mut self,
        encoder: &mut CommandEncoder,
        output: &TextureView,
        frame: &Frame,
        sample: bool,
    ) -> bool {
        let Some(d) = &mut self.detail else {
            return false;
        };
        if d.grid.y == 1 {
            return false;
        }
        let (w, h) = (self.config.width, self.config.height);
        let params = d.parameters(w, h, frame);
        self.queue
            .write_buffer(&d.params, 0, bytemuck::cast_slice(&params));
        if d.buffers.as_ref().map(|b| b.stride) != Some((d.grid.x, d.grid.y)) {
            d.buffers = Some(d.images(&self.device, w, h))
        }
        let b = d.buffers.as_mut().unwrap();
        let i = b.current;
        let mut draw = |label: &str,
                        pipe: &RenderPipeline,
                        targets: &[&TextureView],
                        groups: &[&BindGroup],
                        first: bool,
                        last: bool| {
            let writes = self
                .timer
                .as_ref()
                .filter(|_| sample && (first || last))
                .map(|timer| {
                    let mut writes = PassTimer::writes(timer);
                    if !first {
                        writes.beginning_of_pass_write_index = None
                    }
                    if !last {
                        writes.end_of_pass_write_index = None
                    }
                    writes
                });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some(label),
                timestamp_writes: writes,
                color_attachments: &targets
                    .iter()
                    .map(|view| {
                        Some(RenderPassColorAttachment {
                            view,
                            resolve_target: None,
                            ops: Operations {
                                load: LoadOp::Clear(Color::BLACK),
                                store: StoreOp::Store,
                            },
                        })
                    })
                    .collect::<Vec<_>>(),
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            for (index, group) in groups.iter().enumerate() {
                pass.set_bind_group(index as u32, *group, &[]);
            }
            pass.draw(0..3, 0..1);
        };
        draw(
            "Primary rays",
            &d.geometry,
            &[&b.hits],
            &[&self.group, &d.rays],
            true,
            false,
        );
        draw(
            "Surface lighting",
            &d.lighting,
            &[&b.colour, &b.motion],
            &[&self.group, &b.lighting],
            false,
            false,
        );
        draw(
            "Reconstruct",
            &d.resolve,
            &[output, &b.history[i]],
            &[&b.resolve[i]],
            false,
            true,
        );
        b.current = 1 - i;
        true
    }
}
