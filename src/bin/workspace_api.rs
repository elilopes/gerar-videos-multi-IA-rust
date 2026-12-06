use std::{env, net::SocketAddr};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://multiai-film-studio.db".to_string());
    let address: SocketAddr = env::var("MULTIAI_API_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_string())
        .parse()?;
    println!("MultiAI workspace API listening on {address}");
    crate_api::run(&database_url, address).await
}

mod crate_api {
    use std::net::SocketAddr;

    pub async fn run(database_url: &str, address: SocketAddr) -> anyhow::Result<()> {
        multiai_film_studio_rust::application::http_api::serve(database_url, address).await
    }
}
