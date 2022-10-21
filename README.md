# live-graph-renderer

A high-performance Rust framework for real-time visualization of large, dynamic graph data. It enables developers to build interactive applications that visually represent constantly evolving graph structures and streaming data relationships with exceptional performance and clarity.

## Features (Planned)

*   GPU-accelerated force-directed layout algorithms for dynamic graphs.
*   High-throughput data ingestion and processing for streaming graph updates.
*   Interactive 3D rendering of millions of nodes and edges with level-of-detail (LOD) optimizations.
*   Programmable shaders for custom node/edge styling and advanced visual effects.
*   Pluggable architecture for integrating diverse graph data sources and interaction models.

## Installation

1.  **Install Rust:** If you don't have Rust installed, you can do so using `rustup`:
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```
    Follow the on-screen instructions. This will install `rustc`, `cargo`, and other essential tools.

2.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/live-graph-renderer.git # Replace with actual repo URL
    cd live-graph-renderer
    ```

3.  **Install system dependencies:**
    `live-graph-renderer` uses `wgpu`, which leverages your system's native graphics APIs (Vulkan, Metal, DX12). Ensure your graphics drivers are up to date.
    *   **Linux:** You might need to install development packages for Vulkan (e.g., `libvulkan-dev` on Debian/Ubuntu, `vulkan-headers` and `vulkan-loader` on Arch).
    *   **Windows:** Ensure your graphics drivers are updated. DirectX 12 is usually available by default on modern Windows versions.
    *   **macOS:** Metal is available by default.

## Usage

To build and run the example application:

```bash
cargo run
```

This will open a window displaying a basic graph. You can press `Esc` or close the window to exit.

## Development

The project is structured as a library (`src/lib.rs`) with an example application (`src/main.rs`).
The core rendering logic resides in `src/renderer.rs`.

Feel free to contribute by opening issues or pull requests!