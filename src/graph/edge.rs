//! Defines the fundamental Edge structure for the graph.

/// Represents an edge connecting two nodes in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub id: u64, // Unique ID for the edge itself
    pub source_node_id: u64,
    pub target_node_id: u64,
    pub color: [f32; 4], // RGBA
    pub weight: f32,
}

impl Edge {
    /// Creates a new `Edge` connecting two nodes with a given weight and color.
    pub fn new(id: u64, source: u64, target: u64, weight: f32, color: [f32; 4]) -> Self {
        Edge {
            id,
            source_node_id: source,
            target_node_id: target,
            color,
            weight,
        }
    }

    /// Sets the color of the edge.
    pub fn set_color(&mut self, new_color: [f32; 4]) {
        self.color = new_color;
    }

    /// Sets the weight of the edge.
    pub fn set_weight(&mut self, new_weight: f32) {
        self.weight = new_weight;
    }
}
