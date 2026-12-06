//! Shared application contracts and platform adapters.
pub mod adapters;
#[cfg(not(target_arch = "wasm32"))]
pub mod http_api;
pub mod workspace;
