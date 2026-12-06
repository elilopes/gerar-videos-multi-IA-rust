mod app;
mod application;
mod domain;
mod services;
#[cfg(not(target_arch = "wasm32"))]
mod storage;

fn main() {
    #[cfg(target_arch = "wasm32")]
    dioxus::launch(app::App);

    #[cfg(not(target_arch = "wasm32"))]
    dioxus::LaunchBuilder::desktop().launch(app::App);
}
