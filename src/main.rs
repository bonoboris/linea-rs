use axum::{Router, routing::get};

const ADDR: &str = "localhost:3000";

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health));
    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect(format!("Cannot listen on {ADDR}").as_str());
    println!("linea-rs running on {ADDR}");
    axum::serve(listener, app).await.unwrap();
}
