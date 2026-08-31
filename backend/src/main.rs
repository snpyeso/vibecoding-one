mod agent;
mod ai;
mod api;
mod db;
mod git;
mod masking;
mod models;
mod prompt;

use agent::AgentRunner;
use api::{create_router, AppState};
use std::env;
use std::net::SocketAddr;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_path = env::var("DATABASE_URL").unwrap_or_else(|_| "devforge.db".to_string());
    info!("Initializing SQLite database at: {}", db_path);

    let pool = db::create_pool(&db_path);
    db::init_db(&pool)?;
    info!("Database initialized successfully with schema and seed data");

    let runner = AgentRunner::new(pool.clone());
    let state = AppState { pool, runner };

    let app = create_router(state);

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("DevForge Backend listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
