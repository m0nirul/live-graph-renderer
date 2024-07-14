//! Defines core graph data structures and utilities.

pub mod node;
pub mod edge;

pub use node::Node;
pub use edge::Edge;

/// A placeholder for the main Graph struct that will contain nodes and edges.
/// This will be fleshed out in a future commit.
#[derive(Debug, Default)]
pub struct Graph {
    // Current implementation will be empty; actual collections
    // will be added in a future commit.
}

impl Graph {
    /// Creates a new empty `Graph` instance.
    pub fn new() -> Self {
        Graph::default()
    }
}
