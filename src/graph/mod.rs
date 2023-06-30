//! Core data structures for representing graph elements.

use glam::Vec3;

/// A unique identifier for a graph node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

impl From<u64> for NodeId {
    fn from(id: u64) -> Self {
        NodeId(id)
    }
}

impl From<usize> for NodeId {
    fn from(id: usize) -> Self {
        NodeId(id as u64)
    }
}

/// A unique identifier for a graph edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EdgeId(pub u64);

impl From<u64> for EdgeId {
    fn from(id: u64) -> Self {
        EdgeId(id)
    }
}

impl From<usize> for EdgeId {
    fn from(id: usize) -> Self {
        EdgeId(id as u64)
    }
}

/// Represents a node in the graph.
/// Contains its unique identifier and current 3D position.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub position: Vec3,
    // TODO: Add more node attributes like color, size, label, etc.
}

impl Node {
    /// Creates a new node with a given ID and an initial position.
    pub fn new(id: NodeId, position: Vec3) -> Self {
        Node {
            id,
            position,
        }
    }
}

/// Represents an edge connecting two nodes in the graph.
/// Contains its unique identifier and the IDs of its source and target nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    // TODO: Add more edge attributes like weight, color, style, etc.
}

impl Edge {
    /// Creates a new edge with a given ID, source, and target nodes.
    pub fn new(id: EdgeId, source: NodeId, target: NodeId) -> Self {
        Edge {
            id,
            source,
            target,
        }
    }
}
