use crate::config::XilLogPropertiesConfig;
use crate::level::XilLogLevel;
use crate::runner::XilLogRunner;
use std::sync::{Arc, Mutex, OnceLock};

static RUNNER: OnceLock<Mutex<Option<Arc<XilLogRunner>>>> = OnceLock::new();

pub(crate) fn cell() -> &'static Mutex<Option<Arc<XilLogRunner>>> {
    RUNNER.get_or_init(|| Mutex::new(None))
}

fn get_or_init_runner() -> Arc<XilLogRunner> {
    let mut g = cell().lock().expect("xilore logger mutex poisoned");
    if let Some(r) = g.as_ref() {
        return r.clone();
    }
    let cfg = crate::loader::load();
    let r = Arc::new(XilLogRunner::new(cfg));
    *g = Some(r.clone());
    r
}

/// Global shutdown: stops write/upload worker threads (matches Java `XilLogger.shutdownIfPresent`).
pub fn shutdown_if_present() {
    let g = cell().lock().expect("xilore logger mutex poisoned");
    if let Some(r) = g.as_ref() {
        r.shutdown();
    }
}

/// Replace the global runner with a new configuration after shutting down the previous instance.
pub fn set_config(cfg: XilLogPropertiesConfig) {
    let mut g = cell().lock().expect("xilore logger mutex poisoned");
    if let Some(old) = g.as_ref() {
        old.shutdown();
    }
    let r = Arc::new(XilLogRunner::new(cfg));
    *g = Some(r);
}

/// Lightweight logger handle (name is usually a module path or `module_path!()`).
#[derive(Clone, Debug)]
pub struct XilLogger {
    name: String,
}

impl XilLogger {
    pub fn get_logger(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn trace(&self, message: &str) {
        get_or_init_runner().log(
            XilLogLevel::Trace,
            &self.name,
            message,
            None,
            None,
        );
    }

    pub fn debug(&self, message: &str) {
        get_or_init_runner().log(
            XilLogLevel::Debug,
            &self.name,
            message,
            None,
            None,
        );
    }

    pub fn info(&self, message: &str) {
        get_or_init_runner().log(XilLogLevel::Info, &self.name, message, None, None);
    }

    pub fn warn(&self, message: &str) {
        get_or_init_runner().log(XilLogLevel::Warn, &self.name, message, None, None);
    }

    pub fn error(&self, message: &str) {
        get_or_init_runner().log(XilLogLevel::Error, &self.name, message, None, None);
    }
}

#[cfg(feature = "log-integration")]
mod log_bridge {
    use super::cell;
    use super::get_or_init_runner;
    use crate::level::XilLogLevel;
    use log::{Log, Metadata, Record};

    /// Reads the current global [`XilLogRunner`](crate::XilLogRunner) on each call so `set_config` applies to `log::` too.
    #[derive(Debug, Clone, Copy, Default)]
    pub struct XiloreLoggerAdapter;

    impl Log for XiloreLoggerAdapter {
        fn enabled(&self, metadata: &Metadata) -> bool {
            cell()
                .lock()
                .ok()
                .and_then(|g| {
                    g.as_ref()
                        .map(|r| r.is_level_active(XilLogLevel::from(metadata.level())))
                })
                .unwrap_or(false)
        }

        fn log(&self, record: &Record) {
            let Ok(g) = cell().lock() else {
                return;
            };
            let Some(r) = g.as_ref() else {
                return;
            };
            if !self.enabled(record.metadata()) {
                return;
            }
            let level = XilLogLevel::from(record.level());
            let target = record.target();
            let msg = format!("{}", record.args());
            let line = record.line();
            r.log(level, target, &msg, None, line);
        }

        fn flush(&self) {}
    }

    /// Install this library as the global `log` logger and set max level to `Trace`.
    pub fn init() -> Result<(), log::SetLoggerError> {
        let _ = get_or_init_runner();
        log::set_boxed_logger(Box::new(XiloreLoggerAdapter))?;
        log::set_max_level(log::LevelFilter::Trace);
        Ok(())
    }
}

#[cfg(feature = "log-integration")]
pub use log_bridge::init;
