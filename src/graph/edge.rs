use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub id: u64,
    pub source: u64, // ID of the source node
    pub target: u64, // ID of the target node
    pub weight: f32,
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        // For equality, we primarily rely on the unique ID of the edge.
        // Depending on graph semantics (e.g., directed/undirected, multigraphs),
        // additional checks for source/target might be needed, but a unique
        // ID is generally sufficient for identifying a specific edge instance.
        self.id == other.id
    }
}

impl Eq for Edge {}

impl Hash for Edge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Edge {
    /// Creates a new `Edge` with the given ID, source/target node IDs, and weight.
    pub fn new(id: u64, source: u64, target: u64, weight: f32) -> Self {
        Edge { id, source, target, weight }
    }
}