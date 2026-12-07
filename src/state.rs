use std::sync::Arc;

use crate::config::Config;

#[derive(Debug, Clone)]
pub(crate) struct AppState {
    #[allow(dead_code)]
    pub(crate) config: Arc<Config>,
}

impl AppState {
    pub(crate) fn new(config: &Config) -> Self {
        Self {
            config: Arc::new(config.clone()),
        }
    }
}
