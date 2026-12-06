//! Shared application library for the MultiAI Film Studio desktop app and Web API.
pub mod application;
pub mod domain;
pub mod services;
#[cfg(not(target_arch = "wasm32"))]
pub mod storage;
