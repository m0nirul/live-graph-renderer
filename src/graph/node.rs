use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub id: u64,
    pub position: [f32; 3],
    pub color: [f32; 4],
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Node {}

impl Hash for Node {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Node {
    /// Creates a new `Node` with the given ID, position, and color.
    pub fn new(id: u64, position: [f32; 3], color: [f32; 4]) -> Self {
        Node { id, position, color }
    }
}