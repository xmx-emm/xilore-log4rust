//! Xilore logging for Rust — configuration and outputs aligned with [`xilore-log4j`](https://github.com/xilore/xilore-log4j).
//!
//! - Config files in the working directory: `xilore.yml` → `xilore.json` → `xilore.properties`, then env vars `log.*`.
//! - Outputs: console (print), daily log file (write), HTTP upload (upload).
//!
//! ```no_run
//! use xilore_log4rust::init;
//! use log::info;
//!
//! # fn main() -> Result<(), log::SetLoggerError> {
//! init()?;
//! info!("hello");
//! # Ok(())
//! # }
//! ```

mod appender;
mod config;
mod detail;
mod entity;
mod level;
pub mod loader;
mod logger;
mod runner;
mod util;

pub use config::{XilLogConfig, XilLogPropertiesConfig};
pub use entity::{XilLogEntity, XilLogExcludeItem, XilLogLevelSwitch};
pub use level::XilLogLevel;
pub use loader::{load, load_from_dir, merge_env, normalize_key};
pub use logger::{set_config, shutdown_if_present, XilLogger};
pub use runner::XilLogRunner;

#[cfg(feature = "log-integration")]
pub use logger::init;
