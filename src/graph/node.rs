/// Unique identifier for a node within the graph.
pub type NodeId = u32;

/// Represents a single node in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub position: [f32; 3], // Example: 3D position (x, y, z)
    pub color: [f32; 4],    // Example: RGBA color
    pub size: f32,          // Example: Render size/radius
    // Add other node-specific properties as needed (e.g., label, type, metadata)
}

impl Node {
    /// Creates a new Node with a placeholder ID. The actual unique ID
    /// will be assigned by the `Graph` structure when the node is added.
    pub fn new(position: [f32; 3], color: [f32; 4], size: f32) -> Self {
        Self {
            id: 0, // Placeholder ID
            position,
            color,
            size,
        }
    }
}
