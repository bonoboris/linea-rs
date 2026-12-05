use crate::{config::Config, health, state::AppState};

pub fn build_app(config: &Config) -> axum::Router {
    let state = AppState::new(config);
    axum::Router::new()
        .route("/health", axum::routing::get(health::health))
        .with_state(state)
}
