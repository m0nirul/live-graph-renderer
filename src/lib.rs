//! # Live Graph Renderer
//!
//! A high-performance Rust framework for real-time visualization of large, dynamic graph data.
//!
//! This crate provides a foundation for building interactive 3D graph applications with
//! GPU-accelerated layouts, high-throughput data ingestion, and advanced rendering capabilities.
//!
//! ## Features
//!
//! - **GPU-accelerated Layouts**: Force-directed layout algorithms optimized for dynamic graphs.
//! - **Streaming Data Ingestion**: High-throughput processing for real-time graph updates.
//! - **Interactive 3D Rendering**: Visualize millions of nodes and edges with Level-of-Detail (LOD) optimizations.
//! - **Programmable Shaders**: Customize node/edge styling and implement advanced visual effects.
//! - **Pluggable Architecture**: Integrate diverse graph data sources and interaction models easily.
//!
//! ## Getting Started
//!
//! (This section will be expanded later with examples and usage instructions.)
//!
//! The core components include the [`graph`] data structures, [`renderer`] for visualization,
//! and various utilities for data processing and interaction.

// Re-export modules for easier access
pub mod graph;
pub mod renderer;

// Other public items will be defined here later
