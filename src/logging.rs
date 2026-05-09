use std::fs;
use std::path::PathBuf;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};
use tracing_appender::rolling::{RollingFileAppender, Rotation};

pub fn init_logging(debug_mode: bool) -> Result<tracing_appender::non_blocking::WorkerGuard, std::io::Error> {
    let mut log_dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    log_dir.push("termitur");
    log_dir.push("logs");

    if !log_dir.exists() {
        fs::create_dir_all(&log_dir)?;
    }

    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("termitur")
        .filename_suffix("log")
        .build(&log_dir)
        .map_err(std::io::Error::other)?;

    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    let default_level = if debug_mode {
        "termitur=debug"
    } else {
        "termitur=error,termitur=warn"
    };

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(default_level));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().with_writer(non_blocking))
        .init();

    Ok(guard)
}
