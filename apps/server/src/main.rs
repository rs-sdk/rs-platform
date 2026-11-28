use axum::{Json, Router, routing::get};
use starter_application::health;
use starter_infrastructure::init_tracing;
use std::{env, net::SocketAddr};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let address: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_owned())
        .parse()?;

    let app = Router::new().route("/api/health", get(health_route));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "web API listening");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_route() -> Json<starter_contracts::HealthResponse> {
    Json(health())
}
