use anyhow::{Context, Result};
use memory::InMemoryUserRepository;
use server::AppState;
use system::SystemClock;
use tokio::net::TcpListener;
use tracing::{error, info};

const ADDRESS: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> Result<()> {
    telemetry::init("info,tower_http=debug")?;

    let listener = TcpListener::bind(ADDRESS)
        .await
        .with_context(|| format!("failed to bind {ADDRESS}"))?;

    info!(address = ADDRESS, "server listening");

    // The composition root: choose the real adapters for every service.
    let state = AppState {
        user_repository: InMemoryUserRepository::default(),
        clock: SystemClock,
    };

    axum::serve(listener, server::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server error")?;

    info!("server stopped");

    Ok(())
}

/// Completes when the process receives Ctrl+C, which starts a graceful shutdown.
async fn shutdown_signal() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => info!("shutdown signal received"),
        Err(err) => {
            error!(%err, "cannot listen for Ctrl+C, graceful shutdown disabled");
            std::future::pending::<()>().await;
        }
    }
}
