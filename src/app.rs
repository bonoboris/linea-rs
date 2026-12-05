use crate::health;

pub fn build_app() -> axum::Router {
    axum::Router::new().route("/health", axum::routing::get(health::health))
}
