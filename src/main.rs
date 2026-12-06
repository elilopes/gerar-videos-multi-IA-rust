mod app;
mod domain;
mod services;
mod storage;

fn main() {
    #[cfg(target_arch = "wasm32")]
    dioxus::launch(app::App);

    #[cfg(not(target_arch = "wasm32"))]
    dioxus::LaunchBuilder::desktop().launch(app::App);
}
