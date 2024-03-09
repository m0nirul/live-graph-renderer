//! Core graph data structures and traits.

pub type NodeId = u32;
pub type EdgeId = u32;

/// Represents a node in the graph.
///
/// Contains basic rendering properties and a unique identifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub position: [f32; 3], // 3D position (x, y, z)
    pub color: [f32; 4],    // RGBA color
    pub radius: f32,       // Visual radius/size of the node
    // Future additions: velocity, mass for force-directed layout, custom data payload
}

/// Represents an edge connecting two nodes in the graph.
///
/// Contains basic rendering properties and references to its source and target nodes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub color: [f32; 4],    // RGBA color
    pub thickness: f32,     // Visual thickness of the edge
    // Future additions: weight, direction, custom data payload
}

/// A simple container for graph data.
///
/// Manages collections of nodes and edges.
#[derive(Debug, Default)]
pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    // In a production system, these might be HashMaps for faster ID-based lookup
    // or use a more sophisticated graph library.
}

impl Graph {
    /// Creates a new, empty `Graph`.
    pub fn new() -> Self {
        Graph {
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    /// Adds a node to the graph.
    pub fn add_node(&mut self, node: Node) {
        // In a more robust implementation, we would check for duplicate IDs
        self.nodes.push(node);
    }

    /// Adds an edge to the graph.
    pub fn add_edge(&mut self, edge: Edge) {
        // In a more robust implementation, we would check for duplicate IDs
        self.edges.push(edge);
    }

    /// Returns a slice of all nodes in the graph.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Returns a slice of all edges in the graph.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Returns the number of nodes in the graph.
    pub fn num_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the number of edges in the graph.
    pub fn num_edges(&self) -> usize {
        self.edges.len()
    }
}
