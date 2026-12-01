//! Logging setup shared by every app.

use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub use tracing_subscriber::util::TryInitError;

/// Installs the global logger, writing human-readable lines to stderr.
///
/// The `RUST_LOG` environment variable chooses what gets logged
/// (for example `RUST_LOG=debug`); without it, `default_filter` is used.
///
/// # Errors
///
/// Returns an error if a global logger was already installed.
pub fn init(default_filter: &str) -> Result<(), TryInitError> {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(std::io::stderr))
        .try_init()
}
