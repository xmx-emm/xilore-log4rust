//! Run from repo root: `cargo run --example basic`
//!
//! Optional: create `xilore.yml` in the working directory to tune outputs.

use log::info;
use xilore_log4rust::init;

fn main() -> Result<(), log::SetLoggerError> {
    init()?;
    info!("Hello from xilore-log4rust + log crate");
    xilore_log4rust::shutdown_if_present();
    Ok(())
}
