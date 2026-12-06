pub mod continuity;

// Provider HTTP adapters use the native reqwest client and are compiled only
// for desktop/server targets. The browser build talks to the host application API.
#[cfg(not(target_arch = "wasm32"))]
pub mod providers;
