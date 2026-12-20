#![cfg(any(target_os = "macos", target_os = "ios"))]
//! Metal rendering for GPUI on macOS and iOS.

mod gpu_timer;
mod metal_atlas;
mod metal_renderer;

pub use metal_renderer::*;
