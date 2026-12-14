//! One fullscreen triangle, a uniform block and the fork's WGSL ray marcher.
use crate::{flight::HULL, frame::*, system, Flight};
use crate::{
    shader,
    software::Readback,
    space::{BOUND, CENTRES, COUNT},
    Explorer,
};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::{
    util::{DeviceExt, TextureDataOrder},
    *,
};
mod detail;
mod probe;
mod timer;
use probe::FlightProbe;
use timer::PassTimer;

#[wasm_bindgen]
pub struct Renderer {
    readback: Option<Readback>,
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    layout: PipelineLayout,
    scene: RenderPipeline,
    group: BindGroup,
    frame: Buffer,
    timer: Option<PassTimer>,
    detail: Option<detail::Detail>,
}

#[wasm_bindgen]
pub async fn create_renderer(
    canvas: HtmlCanvasElement,
    explorer: &Explorer,
    software: Option<web_sys::CanvasRenderingContext2d>,
    survey: bool,
    timings: bool,
) -> Result<Renderer, JsValue> {
    let instance = Instance::new(&InstanceDescriptor {
        backends: Backends::BROWSER_WEBGPU,
        ..Default::default()
    });
    let surface = instance
        .create_surface(SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|e| e.to_string())?;
    let adapter = instance
        .request_adapter(&RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .ok_or("No WebGPU adapter available")?;
    let mut desc = DeviceDescriptor::default();
    if timings {
        desc.required_features = adapter.features() & Features::TIMESTAMP_QUERY;
    }
    let (device, queue) = adapter
        .request_device(&desc, None)
        .await
        .map_err(|e| e.to_string())?;
    let mut config = surface
        .get_default_config(&adapter, canvas.width(), canvas.height())
        .ok_or("Unsupported canvas")?;
    // The palette is specified in display RGB.
    config.format = config.format.remove_srgb_suffix();
    config.alpha_mode = CompositeAlphaMode::PreMultiplied;
    let readback = if let Some(context) = software {
        config.format = TextureFormat::Rgba8Unorm;
        Some(Readback::new(&device, &config, context))
    } else {
        surface.configure(&device, &config);
        None
    };

    let frame = device.create_buffer(&BufferDescriptor {
        label: Some("frame"),
        size: (VECTORS * 16) as u64,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let table = device.create_texture_with_data(
        &queue,
        &TextureDescriptor {
            label: Some("Optical depth"),
            size: Extent3d {
                width: 128,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        TextureDataOrder::LayerMajor,
        &system::optical_depth(),
    );
    let sampler = device.create_sampler(&SamplerDescriptor {
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        ..Default::default()
    });
    let group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX_FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 2,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Sampler(SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &group_layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: frame.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(&table.create_view(&Default::default())),
            },
            BindGroupEntry {
                binding: 2,
                resource: BindingResource::Sampler(&sampler),
            },
        ],
    });
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[&group_layout],
        push_constant_ranges: &[],
    });
    // The survey and flight have separate page lifetimes. Compile just the
    // active mode so the driver can drop the other material and light paths.
    let scene = pipeline(
        &device,
        &layout,
        config.format,
        if survey { "Atlas" } else { "Flight" },
        shader::source(explorer, !survey, None),
    )
    .await?;
    let timer = PassTimer::new(&device);
    Ok(Renderer {
        readback,
        surface,
        device,
        queue,
        config,
        layout,
        scene,
        group,
        frame,
        timer,
        detail: None,
    })
}

async fn pipeline(
    device: &Device,
    layout: &PipelineLayout,
    format: TextureFormat,
    label: &str,
    source: String,
) -> Result<RenderPipeline, JsValue> {
    device.push_error_scope(ErrorFilter::Validation);
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some(label),
        source: ShaderSource::Wgsl(source.into()),
    });
    let scene = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: VertexState {
            module: &shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        depth_stencil: None,
        primitive: Default::default(),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    if let Some(err) = device.pop_error_scope().await {
        return Err(err.to_string().into());
    }
    Ok(scene)
}

#[wasm_bindgen]
impl Renderer {
    pub fn resize(&mut self, width: u32, height: u32) {
        if let Some(detail) = &mut self.detail {
            detail.invalidate();
        }
        if let Some(timer) = &mut self.timer {
            timer.reset();
        }
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        if let Some(output) = &mut self.readback {
            output.resize(&self.device, &self.config);
        } else {
            self.surface.configure(&self.device, &self.config);
        }
    }
    pub fn busy(&self) -> bool {
        self.readback.as_ref().is_some_and(|o| o.pending.get())
    }
    pub fn draw(
        &mut self,
        me: &Explorer,
        aspect: f32,
        reference_height: u32,
        quiet: bool,
        sun: f32,
        pulse: f32,
        touch: f32,
    ) -> Result<bool, JsValue> {
        let eye = me.camera(quiet);
        let [right, up, forward] = me.axes();
        let focal = Explorer::focal(aspect);
        let r = me.radius();
        let mut frame = [[0f32; 4]; VECTORS];
        frame[0] = eye.extend(focal).to_array();
        frame[1] = right.extend(aspect).to_array();
        // The reference pixel sets geometric tolerances even when the
        // display samples fewer rays. Only material filtering uses the latter.
        frame[2] = up
            .extend(1. / (reference_height.max(1) as f32 * focal))
            .to_array();
        frame[3] = forward
            .extend(1. / (self.config.height as f32 * focal))
            .to_array();
        frame[4] = me
            .pos
            .extend(if eye.distance(me.pos) > r * 2.7 {
                r
            } else {
                0.
            })
            .to_array();
        frame[5] = [sun, pulse, me.phase as u8 as f32, me.awake as f32];
        frame[6] = me.pivot.extend(touch).to_array();
        for (i, island) in me.islands.iter().enumerate() {
            let k = WORLDS + BODY * i;
            frame[k] = CENTRES[i].extend(BOUND).to_array();
            for (dst, slot) in frame[k + 1..k + BODY].iter_mut().zip(island.params.slots()) {
                *dst = slot.to_array();
            }
        }
        self.present(&frame, 0)
    }
    /// Consume at most one recent pass duration. Never wait for the GPU.
    pub fn motion_ms(&self) -> f64 {
        self.timer.as_ref().map_or(0., PassTimer::take)
    }
    /// Associate a later readback with the last successful submission.
    pub fn sampled_pass(&self) -> bool {
        self.timer.as_ref().is_some_and(|timer| timer.sampled)
    }
    /// Zero disables timing. Use one for sparse idle draws and six in motion.
    pub fn fly(
        &mut self,
        ship: &Flight,
        aspect: f32,
        reference_height: u32,
        quiet: bool,
        sample_interval: u8,
    ) -> Result<bool, JsValue> {
        let frame = Self::flight_frame(ship, aspect, reference_height, quiet, self.config.height);
        self.present(&frame, sample_interval)
    }
    /// Freeze one normal flight pose for the diagnostic page's offscreen target.
    pub fn offscreen(
        &self,
        ship: &Flight,
        aspect: f32,
        reference_height: u32,
        width: u32,
        height: u32,
    ) -> Result<FlightProbe, JsValue> {
        if width == 0 || height == 0 || width.max(height) > 4096 || width * height > 2_200_000 {
            return Err("Invalid probe resolution".into());
        }
        let frame = Self::flight_frame(ship, aspect, reference_height, false, height);
        self.queue
            .write_buffer(&self.frame, 0, bytemuck::cast_slice(&frame));
        Ok(FlightProbe::new(self, width, height))
    }
}
impl Renderer {
    fn flight_frame(
        ship: &Flight,
        aspect: f32,
        reference_height: u32,
        quiet: bool,
        height: u32,
    ) -> [[f32; 4]; VECTORS] {
        let mut frame = [[0f32; 4]; VECTORS];
        let eye = ship.eye(quiet || ship.overview.is_some());
        // Keep the entire silhouette in the shorter dimension on phones.
        let focal = if ship.overview.is_some() {
            1.56 * aspect.min(1.)
        } else {
            Explorer::focal(aspect)
        };
        let q = ship.attitude;
        frame[0][3] = focal;
        frame[1] = (q * glam::Vec3::X).extend(aspect).to_array();
        frame[2] = (q * glam::Vec3::Y)
            .extend(1. / (reference_height.max(1) as f32 * focal))
            .to_array();
        frame[3] = (q * glam::Vec3::NEG_Z)
            .extend(1. / (height as f32 * focal))
            .to_array();
        let delta = (ship.p - eye).as_vec3();
        frame[4] = delta
            .extend(if delta.length() > HULL as f32 * 2.7 {
                HULL as f32
            } else {
                0.
            })
            .to_array();
        let local = ship.is_sirocco();
        if !local {
            frame[5][0] = system::possible_eclipses(&ship.bodies) as f32;
        }
        if ship.crossing() {
            // The local pipeline has no survey wave or cutter.
            frame[5][1] = ship.seal_charge() as f32;
            frame[5][2] = ship.seal_mask() as f32;
        }
        frame[5][3] = ship.awake as f32;
        frame[6] = ship.contact_normal().extend(ship.clock() as f32).to_array();
        // Subtract in double precision before converting to the GPU frame.
        for (i, island) in ship.islands.iter().enumerate() {
            let k = WORLDS + BODY * i;
            if local && i != crate::planetoids::SAND {
                continue;
            }
            let bound = if local {
                crate::sirocco::BOUND as f32
            } else {
                BOUND
            };
            frame[k] = (ship.bodies[i].p - eye).as_vec3().extend(bound).to_array();
            for (dst, slot) in frame[k + 1..k + BODY].iter_mut().zip(island.params.slots()) {
                *dst = slot.to_array();
            }
            if ship.gallery != crate::planetoids::Gallery::Off {
                frame[k + 1 + crate::planetoids::TREE_SLOT][0] = i as f32;
            }
        }
        ship.star
            .uniforms(ship.clock(), &mut frame[CRACKS..OPENINGS]);
        frame[OPENINGS][3] = ship.star.weather().petals;
        // Shared reflection horizon. Do this once instead of a four-body
        // search per metal or glass sample.
        let mut up = glam::vec3(-0.24, 0.92, 0.3).normalize();
        for body in &ship.bodies[..COUNT] {
            let from = (ship.p - body.p).as_vec3();
            let t = ((10. - from.length()) / 6.).clamp(0., 1.);
            up = up.lerp(from.normalize_or_zero(), t * t * (3. - 2. * t));
        }
        if local {
            up = ship.p.as_vec3();
        }
        frame[HORIZON] = up.normalize_or_zero().extend(ship.drive_age).to_array();
        frame[AIRFLOW] = ship.airflow().to_array();
        frame[LINKS..ORB].copy_from_slice(&ship.orb.links());
        frame[ORB] = [
            ship.orb.roll,
            ship.orb.stroke,
            ship.pod_correction(),
            (ship.clock() % 4096.) as f32,
        ];
        frame[STAR] = (ship.bodies[system::SUN].p - eye)
            .as_vec3()
            .extend(if local {
                17.
            } else {
                system::RADIUS[system::SUN] as f32
            })
            .to_array();
        frame[ROTATION] = ship.hull.conjugate().to_array();
        frame[ENGINE] = ship
            .thrust
            .extend(ship.clearance_in_radii() as f32)
            .to_array();
        frame
    }

    fn render_pass(
        &self,
        pipeline: &RenderPipeline,
        encoder: &mut CommandEncoder,
        view: &TextureView,
        timestamp_writes: Option<RenderPassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("Sunfold"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
            })],
            timestamp_writes,
            ..Default::default()
        });
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_pipeline(pipeline);
        pass.draw(0..3, 0..1);
    }

    fn present(
        &mut self,
        frame: &[[f32; 4]; VECTORS],
        sample_interval: u8,
    ) -> Result<bool, JsValue> {
        let mut target = None;
        let texture = if let Some(output) = &self.readback {
            if output.pending.get() {
                return Ok(false);
            }
            &output.texture
        } else {
            let frame = match self.surface.get_current_texture() {
                Ok(frame) => frame,
                Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                    self.surface.configure(&self.device, &self.config);
                    return Ok(false);
                }
                Err(SurfaceError::Timeout) => return Ok(false),
                Err(e) => return Err(e.to_string().into()),
            };
            &target.insert(frame).texture
        };
        let view = texture.create_view(&Default::default());
        self.queue
            .write_buffer(&self.frame, 0, bytemuck::cast_slice(frame));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let sample = self
            .timer
            .as_mut()
            .is_some_and(|timer| timer.due(sample_interval));
        let detail = self.detail_passes(&mut encoder, &view, frame, sample);
        let timer = self.timer.as_ref().filter(|_| sample);
        if !detail {
            self.render_pass(
                &self.scene,
                &mut encoder,
                &view,
                timer.map(PassTimer::writes),
            );
        }
        if let Some(timer) = timer {
            timer.resolve(&mut encoder);
        }
        if let Some(output) = &self.readback {
            output.copy(&mut encoder);
        }
        self.queue.submit([encoder.finish()]);
        if let Some(timer) = timer {
            timer.read(self.queue.get_timestamp_period());
        }
        if let Some(output) = &self.readback {
            output.present();
        } else if let Some(frame) = target {
            frame.present();
        }
        Ok(true)
    }
}
