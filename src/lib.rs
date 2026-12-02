pub mod config;

use std::error::Error;

use axum::{Router, routing::get};
use tokio::signal;

pub async fn run(config: config::Config) -> Result<(), Box<dyn Error>> {
    let app = Router::new().route("/health", get(health));
    let addr = config.addr();
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("linea-rs running on http://{}", &addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(graceful_shutdown())
        .await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}

async fn graceful_shutdown() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            println!("\nShutting down server...")
        },
        _ = terminate => {
            println!("\nShutting down server...")
        },
    }
}
