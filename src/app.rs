use crate::{config::Config, health, state::AppState};

pub fn build_app(config: &Config) -> axum::Router {
    let state = AppState::new(config);
    axum::Router::new()
        .route("/health", axum::routing::get(health::health))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}
