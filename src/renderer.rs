use winit::window::Window;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RendererError {
    #[error("Failed to create WGPU instance.")]
    InstanceCreationFailed,
    #[error("Failed to create WGPU surface for window.")]
    SurfaceCreationFailed,
    #[error("No suitable GPU adapter found.")]
    NoAdapterFound,
    #[error("Failed to request GPU device: {0}")]
    DeviceRequestFailed(#[from] wgpu::RequestDeviceError),
    #[error("Failed to get compatible surface configuration: {0}")]
    IncompatibleSurface(String),
    #[error("Failed to initialize WGPU renderer: {0}")]
    Other(String),
}

pub struct Renderer {
    _instance: wgpu::Instance,
    surface: wgpu::Surface,
    _adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize,
}

impl Renderer {
    pub async fn new(window: &Window) -> Result<Self, RendererError> {
        let size = window.inner_size();

        // The instance is a handle to our GPU
        // Backend::all => Vulkan + Metal + DX12 + Browser WebGPU
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            dx12_shader_compiler: wgpu::Dx12Compiler::Fxc,
            gles_minor_version: wgpu::Gles3MinorVersion::Automatic,
        });

        // # Safety
        // The surface needs to live as long as the window that created it.
        // State owns the window so this should be safe.
        let surface = unsafe { instance.create_surface(window) }
            .map_err(|_| RendererError::SurfaceCreationFailed)?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or(RendererError::NoAdapterFound)?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    features: wgpu::Features::empty(),
                    // WebGL doesn't support all of wgpu's features,
                    // so we'll need to disable them if we want to run on the web.
                    limits: if cfg!(target_arch = "wasm32") {
                        wgpu::Limits::downlevel_webgl2_defaults()
                    } else {
                        wgpu::Limits::default()
                    },
                    label: None,
                },
                None, // Trace path
            )
            .await?;

        let surface_capabilities = surface.get_capabilities(&adapter);
        // Shader code in this tutorial assumes an sRGB surface texture. Using a different
        // one will result all colors coming out darker. If you want to support non
        // sRGB surfaces, you'll need to account for that when drawing to the screen.
        let surface_format = surface_capabilities
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .ok_or_else(|| RendererError::IncompatibleSurface("Surface format not found".to_string()))?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_capabilities.present_modes[0],
            alpha_mode: surface_capabilities.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        Ok(Self {
            _instance: instance,
            surface,
            _adapter: adapter,
            device,
            queue,
            config,
            size,
        })
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn render(&mut self) -> Result<(), RendererError> {
        let output = self.surface
            .get_current_texture()
            .map_err(|e| RendererError::Other(format!("Failed to get current surface texture: {}", e)))?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { 
                            r: 0.1, 
                            g: 0.2, 
                            b: 0.3, 
                            a: 1.0, 
                        }),
                        store: true,
                    },
                })],
                depth_stencil_attachment: None,
            });
            // TODO: Render graph elements here
        }

        // submit will accept anything that implements IntoIter<&'static CommandBuffer>
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}
