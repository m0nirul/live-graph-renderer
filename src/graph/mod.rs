//! This module defines the core data structures for representing a graph.
//! It includes definitions for nodes, edges, and the overarching Graph structure
//! that manages their lifecycle and provides an API for interaction.

pub mod node;
pub mod edge;

use std::collections::HashMap;
use node::{Node, NodeId};
use edge::{Edge, EdgeId};

/// Represents a dynamic graph structure, managing nodes and edges.
/// This struct encapsulates the graph's state and provides a clean API
/// for modifications and queries, improving data integrity and ergonomics.
#[derive(Debug, Default)]
pub struct Graph {
    nodes: HashMap<NodeId, Node>,
    edges: HashMap<EdgeId, Edge>,
    next_node_id: NodeId,
    next_edge_id: EdgeId,
}

impl Graph {
    /// Creates a new, empty graph.
    pub fn new() -> Self {
        Graph::default()
    }

    /// Adds a node to the graph, assigning it a unique ID.
    /// Returns the ID of the newly added node.
    pub fn add_node(&mut self, mut node: Node) -> NodeId {
        let id = self.next_node_id;
        self.next_node_id += 1;
        node.id = id; // Assign the unique ID
        self.nodes.insert(id, node);
        id
    }

    /// Adds an edge to the graph, assigning it a unique ID.
    /// Returns the ID of the newly added edge. Returns `None` if `source` or `target` node does not exist.
    pub fn add_edge(&mut self, mut edge: Edge) -> Option<EdgeId> {
        if !self.nodes.contains_key(&edge.source) || !self.nodes.contains_key(&edge.target) {
            eprintln!(
                "Warning: Attempted to add edge ({} -> {}) with non-existent source or target node.",
                edge.source, edge.target
            );
            return None;
        }

        let id = self.next_edge_id;
        self.next_edge_id += 1;
        edge.id = id; // Assign the unique ID
        self.edges.insert(id, edge);
        Some(id)
    }

    /// Retrieves a reference to a node by its ID.
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// Retrieves a mutable reference to a node by its ID.
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(&id)
    }

    /// Retrieves a reference to an edge by its ID.
    pub fn get_edge(&self, id: EdgeId) -> Option<&Edge> {
        self.edges.get(&id)
    }

    /// Retrieves a mutable reference to an edge by its ID.
    pub fn get_edge_mut(&mut self, id: EdgeId) -> Option<&mut Edge> {
        self.edges.get_mut(&id)
    }

    /// Returns an iterator over all nodes in the graph.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    /// Returns a mutable iterator over all nodes in the graph.
    pub fn nodes_mut(&mut self) -> impl Iterator<Item = &mut Node> {
        self.nodes.values_mut()
    }

    /// Returns an iterator over all edges in the graph.
    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.values()
    }

    /// Returns a mutable iterator over all edges in the graph.
    pub fn edges_mut(&mut self) -> impl Iterator<Item = &mut Edge> {
        self.edges.values_mut()
    }

    /// Returns the total number of nodes in the graph.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the total number of edges in the graph.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    // TODO: Add methods for removing nodes/edges, finding neighbors, clear, etc.
}
