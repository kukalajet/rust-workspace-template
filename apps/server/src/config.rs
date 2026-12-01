use std::net::{AddrParseError, SocketAddr};

/// Environment variable holding the address the server listens on.
const ADDRESS_VAR: &str = "SERVER_ADDRESS";
const DEFAULT_ADDRESS: &str = "127.0.0.1:3000";

/// Server settings, read once at startup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub address: SocketAddr,
}

/// Why the configuration could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{name} has an invalid value {value:?}")]
    InvalidAddress {
        name: &'static str,
        value: String,
        source: AddrParseError,
    },
}

impl Config {
    /// Reads the configuration from environment variables.
    ///
    /// | Variable         | Default          |
    /// |------------------|------------------|
    /// | `SERVER_ADDRESS` | `127.0.0.1:3000` |
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] if a variable is set to an invalid value.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    /// Builds the configuration from any variable lookup, so tests can
    /// pass fixed values instead of touching the real environment.
    fn from_vars(var: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = var(ADDRESS_VAR).unwrap_or_else(|| DEFAULT_ADDRESS.to_owned());
        let address = value
            .parse()
            .map_err(|source| ConfigError::InvalidAddress {
                name: ADDRESS_VAR,
                value,
                source,
            })?;

        Ok(Self { address })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_defaults_when_nothing_is_set() {
        let config = Config::from_vars(|_| None).unwrap();

        assert_eq!(config.address, "127.0.0.1:3000".parse().unwrap());
    }

    #[test]
    fn reads_the_address() {
        let config =
            Config::from_vars(|name| (name == "SERVER_ADDRESS").then(|| "0.0.0.0:8080".to_owned()))
                .unwrap();

        assert_eq!(config.address, "0.0.0.0:8080".parse().unwrap());
    }

    #[test]
    fn rejects_an_invalid_address() {
        let result = Config::from_vars(|_| Some("localhost".to_owned()));

        assert!(matches!(
            result,
            Err(ConfigError::InvalidAddress { value, .. }) if value == "localhost"
        ));
    }
}
