use crate::config::Config;

pub fn init_telemetry(config: &Config) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(config.log_level)
        .try_init()
        .map_err(anyhow::Error::from_boxed)
}
