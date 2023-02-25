//! Core data structures for representing graphs.

use std::collections::HashMap;

/// Represents a unique identifier for a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

/// Represents a unique identifier for an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EdgeId(pub u64);

/// Generic data associated with a node.
/// This will be expanded with actual properties like label, color, size, etc.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeData {
    Empty,
}

/// Generic data associated with an edge.
/// This will be expanded with actual properties like weight, color, style, etc.
#[derive(Debug, Clone, PartialEq)]
pub enum EdgeData {
    Empty,
    Weighted(f32),
}

/// Represents a single node in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub data: NodeData,
}

/// Represents a single edge in the graph.
/// Edges connect two nodes (source and target).
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub data: EdgeData,
}

/// The main graph structure, holding all nodes and edges,
/// along with adjacency information for efficient traversal.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    nodes: HashMap<NodeId, Node>,
    edges: HashMap<EdgeId, Edge>,
    // Adjacency list: for each node, store IDs of incident edges.
    // This allows lookup of all edges connected to a node.
    adjacencies: HashMap<NodeId, Vec<EdgeId>>,
}

impl Graph {
    /// Creates a new empty graph.
    pub fn new() -> Self {
        Graph::default()
    }

    /// Adds a node to the graph.
    /// Returns `true` if the node was added, `false` if a node with the same ID already exists.
    pub fn add_node(&mut self, node: Node) -> bool {
        if self.nodes.contains_key(&node.id) {
            false
        } else {
            self.adjacencies.insert(node.id, Vec::new()); // Initialize adjacency list for new node
            self.nodes.insert(node.id, node);
            true
        }
    }

    /// Adds an edge to the graph.
    /// Returns `true` if the edge was added, `false` if an edge with the same ID already exists
    /// or if source/target nodes do not exist.
    /// Updates adjacency lists for both source and target nodes.
    pub fn add_edge(&mut self, edge: Edge) -> bool {
        // Ensure source and target nodes exist before adding an edge
        if !self.nodes.contains_key(&edge.source) || !self.nodes.contains_key(&edge.target) {
            return false;
        }
        if self.edges.contains_key(&edge.id) {
            false
        } else {
            // Add edge to adjacency list of source node
            self.adjacencies.get_mut(&edge.source).unwrap().push(edge.id);
            // If it's not a self-loop, also add to adjacency list of target node
            if edge.source != edge.target {
                self.adjacencies.get_mut(&edge.target).unwrap().push(edge.id);
            }
            self.edges.insert(edge.id, edge);
            true
        }
    }

    /// Returns a reference to the node with the given ID, if it exists.
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// Returns a reference to the edge with the given ID, if it exists.
    pub fn get_edge(&self, id: EdgeId) -> Option<&Edge> {
        self.edges.get(&id)
    }

    /// Returns an iterator over all nodes in the graph.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    /// Returns an iterator over all edges in the graph.
    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.values()
    }

    /// Returns an iterator over the IDs of edges incident to a given node.
    pub fn incident_edges(&self, node_id: NodeId) -> Option<impl Iterator<Item = &EdgeId>> {
        self.adjacencies.get(&node_id).map(|edges| edges.iter())
    }

    /// Returns an iterator over the neighbors (NodeIds) of a given node.
    /// This iterates through incident edges and determines the connected node.
    pub fn neighbors(&self, node_id: NodeId) -> Option<impl Iterator<Item = NodeId> + '_> {
        self.adjacencies.get(&node_id).map(|edges| {
            edges.iter().filter_map(move |&edge_id| {
                self.edges.get(&edge_id).and_then(|edge| {
                    if edge.source == node_id {
                        Some(edge.target)
                    } else if edge.target == node_id {
                        Some(edge.source)
                    } else {
                        // This case should ideally not happen if adjacencies are correctly maintained.
                        None
                    }
                })
            })
        })
    }
}