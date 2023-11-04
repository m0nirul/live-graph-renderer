use live_graph_renderer::renderer::Renderer;
use winit::{event::*, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};

async fn run() {
    env_logger::init();
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .build(&event_loop)
        .unwrap();

    let mut renderer = Renderer::new(&window).await.unwrap_or_else(|e| {
        eprintln!("Failed to initialize renderer: {}", e);
        // In a real application, you might want a more graceful exit or fallback
        // For now, we'll just panic to make the error visible.
        panic!("Renderer initialization failed.");
    });

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::WindowEvent { 
                ref event, 
                window_id, 
            } if window_id == window.id() => {
                match event {
                    WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                    WindowEvent::Resized(physical_size) => {
                        renderer.resize(*physical_size);
                    },
                    WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
                        renderer.resize(**new_inner_size);
                    },
                    _ => {}
                }
            }
            Event::RedrawRequested(window_id) if window_id == window.id() => {
                match renderer.render() {
                    Ok(_) => {},
                    // Reconfigure the surface if lost
                    Err(live_graph_renderer::renderer::RendererError::Other(msg)) if msg.contains("surface was lost") => {
                         eprintln!("Renderer surface lost, reconfiguring. Error: {}", msg);
                         // TODO: Reconfigure surface (requires adapter and device)
                         // For now, we'll just panic as full reconfig isn't implemented.
                         panic!("Surface lost, reconfig not implemented.");
                    }
                    // The system is out of memory, we should probably quit
                    Err(live_graph_renderer::renderer::RendererError::Other(msg)) if msg.contains("out of memory") => *control_flow = ControlFlow::Exit,
                    Err(e) => eprintln!("Render error: {:?}", e),
                }
            }
            Event::MainEventsCleared => {
                // RedrawRequested will only trigger once, unless we manually
                // request it. (which we do here to constantly redraw)
                window.request_redraw();
            }
            _ => {}
        }
    });
}

fn main() {
    pollster::block_on(run());
}
