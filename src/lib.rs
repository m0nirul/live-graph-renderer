pub mod renderer;

use renderer::GraphRenderer;
use winit::dpi::PhysicalSize;

/// Represents a node in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphNode {
    pub id: u64,
    pub position: (f32, f32, f32), // 3D position
    pub color: (f32, f32, f32, f32), // RGBA
    pub radius: f32,
    // Add more node attributes as needed, e.g., label, metadata
}

/// Represents an edge connecting two nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphEdge {
    pub id: u64,
    pub source_node_id: u64,
    pub target_node_id: u64,
    pub color: (f32, f32, f32, f32), // RGBA
    pub thickness: f32,
    // Add more edge attributes as needed, e.g., weight, label
}

/// A container for the graph data.
pub struct GraphData {
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
    // Potentially a spatial index or other acceleration structures
}

impl GraphData {
    pub fn new() -> Self {
        GraphData {
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: GraphNode) {
        self.nodes.push(node);
    }

    pub fn add_edge(&mut self, edge: GraphEdge) {
        self.edges.push(edge);
    }

    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    pub fn edges(&self) -> &[GraphEdge] {
        &self.edges
    }

    /// Update an existing node's position or other properties.
    pub fn update_node(&mut self, _node: GraphNode) {
        // TODO: Implement actual update logic based on node ID
        log::warn!("GraphData::update_node not fully implemented yet.");
    }

    /// Remove a node by ID.
    pub fn remove_node(&mut self, _node_id: u64) {
        // TODO: Implement actual removal logic
        log::warn!("GraphData::remove_node not fully implemented yet.");
    }
}

/// Main entry point for the live graph renderer.
/// Manages the `GraphRenderer` and `GraphData`.
pub struct LiveGraphRenderer {
    pub renderer: GraphRenderer,
    graph_data: GraphData,
}

impl LiveGraphRenderer {
    /// Initializes the renderer with a Winit window surface and its initial size.
    pub async fn new<W: winit::window::HasRawWindowHandle>(
        window: &W,
        size: PhysicalSize<u32>,
    ) -> Self {
        let renderer = GraphRenderer::new(window, size).await;
        let graph_data = GraphData::new();
        Self {
            renderer,
            graph_data,
        }
    }

    /// Provides mutable access to the graph data for updates.
    pub fn graph_data_mut(&mut self) -> &mut GraphData {
        &mut self.graph_data
    }

    /// Renders the current graph state to the surface.
    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        self.renderer.render(&self.graph_data)
    }

    /// Handles window resizing events.
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        self.renderer.resize(new_size);
    }

    /// Allows access to the underlying WGPU device for advanced use cases (e.g., custom shaders).
    pub fn device(&self) -> &wgpu::Device {
        self.renderer.device()
    }
}