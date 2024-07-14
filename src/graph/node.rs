//! Defines the fundamental Node structure for the graph.

use glam::Vec3;

/// Represents a node in the graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: u64,
    pub position: Vec3,
    pub color: [f32; 4], // RGBA
    pub size: f32,
    // Additional attributes like velocity, force, etc., can be added later
    // for layout algorithms.
}

impl Node {
    /// Creates a new `Node` with a given ID, initial position, color, and size.
    pub fn new(id: u64, position: Vec3, color: [f32; 4], size: f32) -> Self {
        Node {
            id,
            position,
            color,
            size,
        }
    }

    /// Sets the position of the node.
    pub fn set_position(&mut self, new_pos: Vec3) {
        self.position = new_pos;
    }

    /// Sets the color of the node.
    pub fn set_color(&mut self, new_color: [f32; 4]) {
        self.color = new_color;
    }
}
