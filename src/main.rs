use axum::{Router, routing::get};

const ADDR: &str = "localhost:3000";

async fn root() -> &'static str {
    "Hello from linea-rs!"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));
    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect(format!("Cannot listen on {ADDR}").as_str());
    println!("linea-rs running on {ADDR}");
    axum::serve(listener, app).await.unwrap();
}
