use super::node::NodeId;

/// Unique identifier for an edge within the graph.
pub type EdgeId = u32;

/// Represents a single edge connecting two nodes in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub color: [f32; 4], // Example: RGBA color
    pub weight: f32,     // Example: Edge weight/strength
    // Add other edge-specific properties as needed (e.g., type, label)
}

impl Edge {
    /// Creates a new Edge with a placeholder ID. The actual unique ID
    /// will be assigned by the `Graph` structure when the edge is added.
    pub fn new(source: NodeId, target: NodeId, color: [f32; 4], weight: f32) -> Self {
        Self {
            id: 0, // Placeholder ID
            source,
            target,
            color,
            weight,
        }
    }
}
