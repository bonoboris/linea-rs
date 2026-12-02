use std::str::FromStr;

use thiserror::Error;

pub struct Config {
    host: Field,
    port: Field<u32>,
}

impl Config {
    pub(crate) fn new(host: &str, port: u32) -> Config {
        Config {
            host: Field(host.to_string()),
            port: Field(port),
        }
    }
    pub fn from_env() -> Result<Config, ConfigError> {
        Ok(Config {
            host: Field::from_env_default("HOST", "127.0.0.1")?,
            port: Field::from_env_default("PORT", 3000u32)?,
        })
    }

    pub(crate) fn host(&self) -> &str {
        &self.host.0
    }
    pub(crate) fn port(&self) -> u32 {
        self.port.0
    }

    pub(crate) fn addr(&self) -> String {
        format!("{}:{}", self.host(), self.port())
    }
}

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Missing environment variable: {0}")]
    Missing(String),
    #[error("Environment variable must be unicode: {name}: {source}")]
    NotUnicode { name: String, source: anyhow::Error },
    #[error("Cannot parse environment variable: {name}: {source}")]
    CannotParse { name: String, source: anyhow::Error },
}

pub(crate) struct Field<T: FromStr = String>(T);

impl<T: FromStr> Field<T>
where
    T::Err: 'static + std::error::Error + Send + Sync,
{
    fn from_env(name: &str) -> Result<Field<T>, ConfigError> {
        let raw = load_env(name)?;
        match raw.parse::<T>() {
            Ok(value) => Ok(Field(value)),
            Err(err) => Err(ConfigError::CannotParse {
                name: name.to_string(),
                source: err.into(),
            }),
        }
    }
    fn from_env_default(name: &str, default: impl Into<T>) -> Result<Field<T>, ConfigError> {
        match Self::from_env(name) {
            Ok(field) => Ok(field),
            Err(ConfigError::Missing(_)) => Ok(Field(default.into())),
            Err(err) => Err(err),
        }
    }
    fn from_env_optional(name: &str) -> Result<Option<Field<T>>, ConfigError> {
        match Self::from_env(name) {
            Ok(field) => Ok(Some(field)),
            Err(ConfigError::Missing(_)) => Ok(None),
            Err(err) => Err(err),
        }
    }
}

fn load_env(name: &str) -> Result<String, ConfigError> {
    std::env::var(name).map_err(|err| match err {
        std::env::VarError::NotPresent => ConfigError::Missing(name.to_string()),
        std::env::VarError::NotUnicode(_) => ConfigError::NotUnicode {
            name: name.to_string(),
            source: err.into(),
        },
    })
}
