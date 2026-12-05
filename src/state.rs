use std::sync::Arc;

use crate::config::Config;

#[derive(Debug, Clone)]
pub(crate) struct AppState {
    pub(crate) config: Arc<Config>,
}

impl AppState {
    pub(crate) fn new(config: &Config) -> Self {
        return Self {
            config: Arc::new(config.clone()),
        };
    }
}
