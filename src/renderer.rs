use winit::{
    dpi::PhysicalSize,
    window::HasRawWindowHandle,
};
use crate::{GraphData, GraphNode, GraphEdge}; // Import graph data structs from lib

/// Manages the WGPU rendering context and resources.
pub struct GraphRenderer {
    surface: wgpu::Surface,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
    // Add render pipelines, bind groups, vertex buffers, etc. here later
}

impl GraphRenderer {
    /// Creates a new `GraphRenderer` instance.
    /// It initializes WGPU with the provided window surface and its initial size.
    pub async fn new<W: HasRawWindowHandle>(window: &W, size: PhysicalSize<u32>) -> Self {

        // The instance is a handle to our GPU
        // Backends::all => Vulkan + Metal + DX12 + Browser WebGPU
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        // # Safety
        // The surface needs to live as long as the window that created it.
        // `window` is a reference, so it outlives this method.
        let surface = unsafe { instance.create_surface(window).unwrap() };

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance, // Prefer dedicated GPU
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find an appropriate adapter");

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Graph Renderer Device"),
                    features: wgpu::Features::empty(), // Start with minimal features
                    limits: wgpu::Limits::default(),
                },
                None, // Trace path
            )
            .await
            .expect("Failed to create device");

        let surface_capabilities = surface.get_capabilities(&adapter);
        // Shader code in this tutorial assumes an sRGB surface texture. Using a different
        // one will result all colors coming out darker. If you want to support non
        // sRGB surfaces, you'll need to account for that when drawing to the surface.
        let surface_format = surface_capabilities
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_capabilities.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_capabilities.present_modes[0], // Vsync
            alpha_mode: surface_capabilities.alpha_modes[0],
            view_formats: vec![],
        };
        surface.configure(&device, &config);

        Self {
            surface,
            device,
            queue,
            config,
            size,
        }
    }

    /// Returns the current size of the rendering surface.
    pub fn size(&self) -> PhysicalSize<u32> {
        self.size
    }

    /// Handles surface resizing events.
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Access to the underlying WGPU device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Renders the current graph data to the surface.
    pub fn render(&mut self, graph_data: &GraphData) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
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
                label: Some("Graph Render Pass"),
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
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // TODO: Implement actual drawing logic for nodes and edges
            // _render_pass.set_pipeline(...);
            // _render_pass.set_bind_group(...);
            // _render_pass.draw_indexed(...);
            log::info!("Rendering {} nodes and {} edges (placeholder).", graph_data.nodes().len(), graph_data.edges().len());
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}
