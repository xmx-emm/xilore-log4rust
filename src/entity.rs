use crate::level::XilLogLevel;
use std::collections::HashSet;

/// Per-level sinks: print (console), write (file), upload (HTTP).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XilLogLevelSwitch {
    pub print: bool,
    pub write: bool,
    pub upload: bool,
}

impl XilLogLevelSwitch {
    pub fn any(self) -> bool {
        self.print || self.write || self.upload
    }
}

/// Exclude rule: match logger name (package or class); optional level filter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XilLogExcludeItem {
    pub pattern: String,
    /// `None` means all levels.
    pub levels: Option<HashSet<XilLogLevel>>,
}

impl XilLogExcludeItem {
    pub fn applies_to(&self, level: XilLogLevel) -> bool {
        match &self.levels {
            None => true,
            Some(s) => s.contains(&level),
        }
    }
}

/// One log line plus metadata for appenders and upload JSON.
#[derive(Clone, Debug)]
pub struct XilLogEntity {
    pub level: XilLogLevel,
    pub message: String,
    pub timestamp_ms: i64,
    pub thread_name: String,
    pub logger_name: String,
    pub app_name: String,
    pub throwable_stack_trace: Option<String>,
    pub container_id: String,
    pub basic_log: String,
    pub timestamp_iso: String,
}

impl XilLogEntity {
    pub fn timestamp_iso(&self) -> &str {
        &self.timestamp_iso
    }
}
