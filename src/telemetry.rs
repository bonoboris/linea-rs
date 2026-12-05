use crate::config::Config;

pub fn init_telemetry(config: &Config) -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .try_init()
        .map_err(anyhow::Error::from_boxed)
}
