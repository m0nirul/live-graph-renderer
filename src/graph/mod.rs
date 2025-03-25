//! # Graph Data Structures
//!
//! This module defines the core data structures for representing graphs within the `live-graph-renderer`
//! framework. It includes definitions for [`Node`]s and [`Edge`]s, along with methods for
//! managing their properties and relationships.
//!
//! The graph structures are designed to be efficient for dynamic updates and high-performance
//! rendering, supporting large-scale graphs with millions of elements.
//!
//! ## Contents
//!
//! - [`node`]: Module containing the `Node` struct and related types.
//! - [`edge`]: Module containing the `Edge` struct and related types.
//! - (Other graph-related structures and traits will be added here.)

pub mod node;
pub mod edge;

// Potentially add a Graph struct later that orchestrates nodes and edges.
// For now, these modules define the components.
