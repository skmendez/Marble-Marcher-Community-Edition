//! Browser WebGPU path. One depth attachment, one opaque pass, no texture
//! fetches. The sky is last to skip work behind opaque geometry.
use crate::{mesh::Mesh, race::Race};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::{util::DeviceExt, *};

#[wasm_bindgen]
pub struct Renderer {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    depth: TextureView,
    scene: RenderPipeline,
    sky: RenderPipeline,
    group: BindGroup,
    frame: Buffer,
    world: Buffer,
    level: usize,
    starts: Mesh,
    objects: Buffer,
    dynamic: Mesh,
}

fn depth_target(device: &Device, config: &SurfaceConfiguration) -> TextureView {
    device
        .create_texture(&TextureDescriptor {
            label: Some("depth"),
            size: Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth24Plus,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn bake(device: &Device, race: &Race) -> (Buffer, Mesh) {
    let mut world = Mesh::world(race);
    let buffer = device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("observatory"),
        contents: bytemuck::cast_slice(&world.data),
        usage: BufferUsages::VERTEX,
    });
    world.data = Vec::new();
    (buffer, world)
}

#[wasm_bindgen]
pub async fn create_renderer(canvas: HtmlCanvasElement, race: &Race) -> Result<Renderer, JsValue> {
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
    let (device, queue) = adapter
        .request_device(&DeviceDescriptor::default(), None)
        .await
        .map_err(|e| e.to_string())?;
    let mut config = surface
        .get_default_config(&adapter, canvas.width(), canvas.height())
        .ok_or("Unsupported canvas")?;
    // The palette is specified in display RGB.
    config.format = config.format.remove_srgb_suffix();
    config.alpha_mode = CompositeAlphaMode::PreMultiplied;
    surface.configure(&device, &config);
    let depth = depth_target(&device, &config);
    let frame = device.create_buffer(&BufferDescriptor {
        label: Some("frame"),
        size: 64,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &group_layout,
        entries: &[BindGroupEntry {
            binding: 0,
            resource: frame.as_entire_binding(),
        }],
    });
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[&group_layout],
        push_constant_ranges: &[],
    });
    device.push_error_scope(ErrorFilter::Validation);
    let shader = device.create_shader_module(include_wgsl!("sun.wgsl"));
    let vertices = [VertexBufferLayout {
        array_stride: 32,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2],
    }];
    let pipeline = |sky: bool| {
        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some(if sky { "sky_vertex" } else { "world_vertex" }),
                compilation_options: Default::default(),
                buffers: if sky { &[] } else { &vertices },
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some(if sky {
                    "sky_fragment"
                } else {
                    "world_fragment"
                }),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth24Plus,
                depth_write_enabled: !sky,
                depth_compare: CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        })
    };
    let scene = pipeline(false);
    let sky = pipeline(true);
    if let Some(err) = device.pop_error_scope().await {
        return Err(err.to_string().into());
    }
    let (world, starts) = bake(&device, race);
    let objects = device.create_buffer(&BufferDescriptor {
        label: Some("moving geometry"),
        size: 12000 * 32,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    Ok(Renderer {
        surface,
        device,
        queue,
        config,
        depth,
        scene,
        sky,
        group,
        frame,
        world,
        starts,
        level: race.index,
        objects,
        dynamic: Mesh::default(),
    })
}

#[wasm_bindgen]
impl Renderer {
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
        self.depth = depth_target(&self.device, &self.config);
    }
    pub fn draw(&mut self, race: &Race, time: f32, menu: f32) -> Result<bool, JsValue> {
        if self.level != race.index {
            (self.world, self.starts) = bake(&self.device, race);
            self.level = race.index;
        }
        let target = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(false);
            }
            Err(SurfaceError::Timeout) => return Ok(false),
            Err(e) => return Err(e.to_string().into()),
        };
        let view = target.texture.create_view(&Default::default());
        let aspect = self.config.width as f32 / self.config.height as f32;
        let p = race.pos;
        let portrait = (1.35 - aspect).clamp(0., 1.);
        let pitch = 0.215 - menu * 0.095;
        let shift = 0.36 * menu * ((aspect - 0.8) * 2.).clamp(0., 1.);
        let zoom = 1.86 - portrait * 0.54 - race.turbo * 0.09;
        let camera_x =
            p.x.clamp(-4., 4.) * (0.6 + 0.32 * portrait) + menu * (0.45 * time.sin() - 0.7);
        let camera_y =
            3.48 + portrait * 1.5 + (p.y - 0.52).max(0.) * 0.27 - menu * (1.85 + portrait * 0.9);
        let camera_z = p.z - 5.8 - portrait * 2.7 + menu * (2.45 + portrait * 1.2);
        let uniform = [
            camera_x,
            camera_y,
            camera_z,
            time,
            p.x,
            p.y,
            p.z,
            race.turbo,
            aspect,
            zoom,
            pitch,
            shift,
            race.index as f32,
            race.pulse,
            menu,
            if race.diving { 1. } else { 0. },
        ];
        self.queue
            .write_buffer(&self.frame, 0, bytemuck::cast_slice(&uniform));
        self.dynamic.dynamic(race, time);
        self.queue
            .write_buffer(&self.objects, 0, bytemuck::cast_slice(&self.dynamic.data));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Sunfold"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_pipeline(&self.scene);
            pass.set_vertex_buffer(0, self.objects.slice(..));
            pass.draw(0..self.dynamic.data.len() as u32, 0..1);
            pass.set_vertex_buffer(0, self.world.slice(..));
            pass.draw(self.starts.visible(p.z), 0..1);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([encoder.finish()]);
        target.present();
        Ok(true)
    }
}
