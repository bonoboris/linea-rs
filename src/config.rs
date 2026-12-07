use serde::Deserialize;

#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Off,
}

impl From<LogLevel> for tracing::level_filters::LevelFilter {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Trace => tracing::level_filters::LevelFilter::TRACE,
            LogLevel::Debug => tracing::level_filters::LevelFilter::DEBUG,
            LogLevel::Info => tracing::level_filters::LevelFilter::INFO,
            LogLevel::Warn => tracing::level_filters::LevelFilter::WARN,
            LogLevel::Error => tracing::level_filters::LevelFilter::ERROR,
            LogLevel::Off => tracing::level_filters::LevelFilter::OFF,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub(crate) log_level: LogLevel,
    pub(crate) host: String,
    pub(crate) port: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            log_level: LogLevel::Debug,
            host: "127.0.0.1".to_string(),
            port: 3000,
        }
    }
}

impl Config {
    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

pub struct ConfigBuilder {
    builder: config::ConfigBuilder<config::builder::DefaultState>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self {
            builder: config::Config::builder(),
        }
    }

    /// Given the basename of a file, will attempt to locate a file by setting
    /// its extension to a registered format.
    pub fn yaml(mut self, base_name: &str) -> Self {
        self.builder = self
            .builder
            .add_source(config::File::with_name(base_name).required(false));
        self
    }

    pub fn env(mut self, prefix: &str) -> Self {
        self.builder = self
            .builder
            .add_source(config::Environment::with_prefix(prefix));
        self
    }

    pub fn override_value(
        mut self,
        key: &str,
        value: impl Into<config::Value>,
    ) -> Result<Self, config::ConfigError> {
        self.builder = self.builder.set_override(key, value)?;
        Ok(self)
    }

    pub fn build<T: serde::de::DeserializeOwned>(self) -> Result<T, config::ConfigError> {
        self.builder.build()?.try_deserialize()
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}
