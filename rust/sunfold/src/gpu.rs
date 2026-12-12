//! One fullscreen triangle, a uniform block and the fork's WGSL ray marcher.
use crate::{
    shader,
    software::Readback,
    space::{BOUND, CENTRES, COUNT},
    Explorer,
};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use wgpu::*;

#[wasm_bindgen]
pub struct Renderer {
    readback: Option<Readback>,
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    scene: RenderPipeline,
    group: BindGroup,
    frame: Buffer,
}
const BODY: usize = 15; // bounding sphere + fourteen parameter slots
const VECTORS: usize = 7 + COUNT * BODY;

#[wasm_bindgen]
pub async fn create_renderer(
    canvas: HtmlCanvasElement,
    explorer: &Explorer,
    software: Option<web_sys::CanvasRenderingContext2d>,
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
    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("Sunfold"),
        source: ShaderSource::Wgsl(shader::source(explorer).into()),
    });
    let scene = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("Atlas"),
        layout: Some(&layout),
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
            targets: &[Some(config.format.into())],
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
    Ok(Renderer {
        readback,
        surface,
        device,
        queue,
        config,
        scene,
        group,
        frame,
    })
}

#[wasm_bindgen]
impl Renderer {
    pub fn resize(&mut self, width: u32, height: u32) {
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
            let k = 7 + BODY * i;
            frame[k] = CENTRES[i].extend(BOUND).to_array();
            for (dst, slot) in frame[k + 1..k + BODY].iter_mut().zip(island.params.slots()) {
                *dst = slot.to_array();
            }
        }
        self.queue
            .write_buffer(&self.frame, 0, bytemuck::cast_slice(&frame));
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
                depth_stencil_attachment: None,
                ..Default::default()
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_pipeline(&self.scene);
            pass.draw(0..3, 0..1);
        }
        if let Some(output) = &self.readback {
            output.copy(&mut encoder);
        }
        self.queue.submit([encoder.finish()]);
        if let Some(output) = &self.readback {
            output.present();
        } else if let Some(frame) = target {
            frame.present();
        }
        Ok(true)
    }
}
