use live_graph_renderer::{LiveGraphRenderer, GraphNode, GraphEdge, GraphData}; // Import from our lib
use winit::{
    event::{Event, WindowEvent, KeyEvent, ElementState},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};
use pollster::block_on; // For async main setup
use log::info;

fn main() {
    env_logger::init(); // Initialize logging

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Live Graph Renderer")
        .build(&event_loop)
        .unwrap();

    // State holds our `LiveGraphRenderer` and any other application state.
    let mut app_state = block_on(LiveGraphRenderer::new(&window, window.inner_size()));

    // Example graph data setup
    let mut initial_graph_data = GraphData::new();
    initial_graph_data.add_node(GraphNode {
        id: 1,
        position: (0.0, 0.0, 0.0),
        color: (1.0, 0.0, 0.0, 1.0),
        radius: 0.1,
    });
    initial_graph_data.add_node(GraphNode {
        id: 2,
        position: (0.5, 0.5, 0.0),
        color: (0.0, 1.0, 0.0, 1.0),
        radius: 0.15,
    });
    initial_graph_data.add_edge(GraphEdge {
        id: 101,
        source_node_id: 1,
        target_node_id: 2,
        color: (1.0, 1.0, 1.0, 1.0),
        thickness: 0.01,
    });
    // Add this initial data to the app_state's graph
    *app_state.graph_data_mut() = initial_graph_data;
    info!("Initialized with example graph data.");


    event_loop.run(move |event, elwt| {
        match event {
            Event::WindowEvent {
                ref event,
                window_id,
            } if window_id == window.id() => match event {
                WindowEvent::CloseRequested
                | WindowEvent::KeyboardInput {
                    event:
                        KeyEvent {
                            state: ElementState::Pressed,
                            physical_key: PhysicalKey::Code(KeyCode::Escape),
                            ..
                        },
                    ..
                } => elwt.exit(),
                WindowEvent::Resized(physical_size) => {
                    app_state.resize(*physical_size);
                }
                WindowEvent::RedrawRequested => {
                    match app_state.render() {
                        Ok(_) => {}
                        // Reconfigure the surface if lost
                        Err(wgpu::SurfaceError::Lost) => app_state.resize(app_state.renderer.size()),
                        // The system is out of memory, we should probably exit
                        Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                        // All other errors (Outdated, Timeout) should be resolved by the next frame
                        Err(e) => eprintln!("{:?}", e),
                    }
                }
                _ => {}
            },
            Event::AboutToWait => {
                // RedrawRequested will only trigger once, unless we manually request it.
                window.request_redraw();
            }
            _ => {}
        }
    }).unwrap();
}