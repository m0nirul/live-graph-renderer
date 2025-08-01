//! `live-graph-renderer` is a high-performance Rust framework for real-time visualization
//! of large, dynamic graph data.
//!
//! This crate provides the core components for building applications that need to display
//! and interact with evolving graph structures efficiently. It leverages GPU acceleration
//! for layout algorithms and rendering to handle millions of nodes and edges with smooth,
//! interactive 3D graphics.
//!
//! ## Key Features:
//!
//! - GPU-accelerated force-directed layout algorithms for dynamic graphs.
//! - High-throughput data ingestion and processing for streaming graph updates.
//! - Interactive 3D rendering of millions of nodes and edges with level-of-detail (LOD) optimizations.
//! - Programmable shaders for custom node/edge styling and advanced visual effects.
//! - Pluggable architecture for integrating diverse graph data sources and interaction models.
//!
//! ## Modules:
//!
//! - `graph`: Defines the core data structures for nodes, edges, and the graph itself.
//! - `renderer`: Contains the rendering engine and related components for 3D visualization.

pub mod graph;
pub mod renderer;

// Future modules will be added here, e.g., layout, input, data_source
