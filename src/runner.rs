use crate::appender::{XilLogPrintAppender, XilLogUploadAppender, XilLogWriteAppender};
use crate::config::XilLogConfig;
use crate::config::XilLogPropertiesConfig;
use crate::detail::parse_level_switch;
use crate::entity::{XilLogEntity, XilLogExcludeItem, XilLogLevelSwitch};
use crate::level::XilLogLevel;
use crate::util::date_format::{format_timestamp_ms, timestamp_iso_utc};

const TIMESTAMP_WIDTH: usize = 23;
const LEVEL_WIDTH: usize = 5;
const THREAD_WIDTH: usize = 26;
const APP_NAME_WIDTH: usize = 10;
const LOGGER_NAME_WIDTH: usize = 50;

pub struct XilLogRunner {
    detail_map: [XilLogLevelSwitch; 5],
    exclude: Vec<XilLogExcludeItem>,
    print: XilLogPrintAppender,
    write: XilLogWriteAppender,
    upload: Option<XilLogUploadAppender>,
    date_format: String,
    compress_width: bool,
    cached_app_name: String,
    cached_container_id: String,
}

impl XilLogRunner {
    pub fn new(cfg: XilLogPropertiesConfig) -> Self {
        let mut detail_map = [XilLogLevelSwitch::default(); 5];
        for level in XilLogLevel::ALL {
            detail_map[level_idx(level)] = parse_level_switch(&cfg.detail(level));
        }
        let exclude = cfg.log_exclude().to_vec();
        let print = XilLogPrintAppender::new(&cfg);
        let write = XilLogWriteAppender::new(&cfg);
        let upload = if cfg.upload_host().trim().is_empty() {
            None
        } else {
            Some(XilLogUploadAppender::new(&cfg))
        };
        let date_format = cfg.date_format().to_string();
        let compress_width = cfg.compress_width();
        let cached_app_name = cfg.app_name().to_string();
        let cached_container_id = cfg.container_id().to_string();
        Self {
            detail_map,
            exclude,
            print,
            write,
            upload,
            date_format,
            compress_width,
            cached_app_name,
            cached_container_id,
        }
    }

    pub fn shutdown(&self) {
        self.write.shutdown();
        if let Some(u) = &self.upload {
            u.shutdown();
        }
    }

    /// True if this level has at least one of print/write/upload enabled (ignores per-logger exclude).
    pub fn is_level_active(&self, level: XilLogLevel) -> bool {
        !self.should_skip(level)
    }

    fn switch(&self, level: XilLogLevel) -> XilLogLevelSwitch {
        self.detail_map[level_idx(level)]
    }

    fn should_skip(&self, level: XilLogLevel) -> bool {
        !self.switch(level).any()
    }

    pub fn log(
        &self,
        level: XilLogLevel,
        logger_name: &str,
        message: &str,
        throwable_stack: Option<String>,
        source_line: Option<u32>,
    ) {
        if self.should_skip(level) {
            return;
        }
        if is_excluded(level, logger_name, &self.exclude) {
            return;
        }

        let logger_name = logger_name;
        let display_logger = format_logger_with_line(logger_name, source_line);
        let current = std::thread::current();
        let thread_name = current.name().unwrap_or("").to_string();
        let thread_id = thread_id_numeric();
        // Rust has no `ThreadGroup`; keep third field empty (Java uses group name, often "main" → `M`).
        let thread_group = "";
        let thread_display = format_thread_display(
            &thread_name,
            thread_id,
            thread_group,
            self.compress_width,
        );

        let ts = chrono::Utc::now().timestamp_millis();
        let time_str = format_timestamp_ms(ts, &self.date_format);
        let stack = throwable_stack;
        let basic_log = format_basic_log(
            level,
            &time_str,
            &thread_display,
            &self.cached_app_name,
            &display_logger,
            message,
            stack.as_deref(),
            self.compress_width,
        );

        let timestamp_iso = timestamp_iso_utc(ts);
        let entity = XilLogEntity {
            level,
            message: message.to_string(),
            timestamp_ms: ts,
            thread_name,
            logger_name: logger_name.to_string(),
            app_name: self.cached_app_name.clone(),
            throwable_stack_trace: stack,
            container_id: self.cached_container_id.clone(),
            basic_log,
            timestamp_iso,
        };

        let sw = self.switch(level);
        if sw.print {
            self.print.append(&entity);
        }
        if sw.write {
            self.write.append(&entity.basic_log);
        }
        if sw.upload {
            if let Some(u) = &self.upload {
                u.append(entity.clone());
            }
        }
    }
}

fn thread_id_numeric() -> u64 {
    // `ThreadId` is opaque; use a deterministic hash for a numeric display similar to Java `threadId`.
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let id = std::thread::current().id();
    let mut h = DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

fn level_idx(level: XilLogLevel) -> usize {
    match level {
        XilLogLevel::Trace => 0,
        XilLogLevel::Debug => 1,
        XilLogLevel::Info => 2,
        XilLogLevel::Warn => 3,
        XilLogLevel::Error => 4,
    }
}

fn is_excluded(level: XilLogLevel, logger_name: &str, items: &[XilLogExcludeItem]) -> bool {
    if logger_name.is_empty() || items.is_empty() {
        return false;
    }
    for item in items {
        let pattern = item.pattern.trim();
        if pattern.is_empty() {
            continue;
        }
        if !item.applies_to(level) {
            continue;
        }
        let matched = if pattern.ends_with('.') {
            logger_name.starts_with(pattern)
        } else {
            let with_dot = format!("{pattern}.");
            logger_name == pattern || logger_name.starts_with(&with_dot)
        };
        if matched {
            return true;
        }
    }
    false
}

fn format_thread_display(name: &str, thread_id: u64, group: &str, compress: bool) -> String {
    let name = name;
    let group = group;
    let raw = format!("{name},{thread_id},{group}");
    if raw.len() <= THREAD_WIDTH {
        return raw;
    }
    if !compress {
        return raw;
    }
    format!("_{}", &raw[raw.len().saturating_sub(THREAD_WIDTH - 1)..])
}

fn format_logger_with_line(logger_name: &str, line: Option<u32>) -> String {
    let line_str = line.map(|n| n.to_string()).unwrap_or_else(|| "?".to_string());
    if logger_name.is_empty() {
        return format!("(: {line_str})");
    }
    match logger_name.rfind('.') {
        None | Some(0) => format!("({logger_name}:{line_str})"),
        Some(last_dot) => {
            let package_part = &logger_name[..last_dot];
            let simple_class = &logger_name[last_dot + 1..];
            format!("{package_part}.{simple_class}:{line_str} ->")
        }
    }
}

fn format_basic_log(
    level: XilLogLevel,
    time_str: &str,
    thread_display: &str,
    app_name: &str,
    logger_display: &str,
    message: &str,
    stack: Option<&str>,
    compress_width: bool,
) -> String {
    let time_pad = pad_right(time_str, TIMESTAMP_WIDTH);
    let level_pad = pad_right(level.name(), LEVEL_WIDTH);
    let thread_pad = left_pad_spaces(thread_display, THREAD_WIDTH);
    let logger_pad = left_pad_spaces(
        &abbreviate_logger_name(logger_display, compress_width),
        LOGGER_NAME_WIDTH,
    );
    let mut sb = String::with_capacity(256 + message.len() + stack.map(|s| s.len()).unwrap_or(0));
    sb.push_str(&time_pad);
    sb.push_str(" [");
    sb.push_str(&level_pad);
    sb.push_str("] ");
    let app = app_name.trim();
    if !app.is_empty() {
        sb.push('[');
        sb.push_str(&pad_right(app, APP_NAME_WIDTH));
        sb.push_str("] ");
    }
    sb.push('[');
    sb.push_str(&thread_pad);
    sb.push_str("] ");
    sb.push_str(&logger_pad);
    sb.push(' ');
    sb.push_str(message);
    if let Some(st) = stack {
        if !st.is_empty() {
            sb.push_str(line_sep());
            sb.push_str(st);
        }
    }
    sb
}

fn pad_right(s: &str, width: usize) -> String {
    let s = s;
    let len = s.chars().count();
    if len == width {
        return s.to_string();
    }
    if len > width {
        return s.chars().take(width).collect();
    }
    let pad = width - len;
    format!("{s}{}", " ".repeat(pad))
}

fn left_pad_spaces(s: &str, width: usize) -> String {
    if width == 0 {
        return s.to_string();
    }
    let len = s.chars().count();
    if len == width {
        return s.to_string();
    }
    if len > width {
        return s.chars().take(width).collect();
    }
    format!("{}{s}", " ".repeat(width - len))
}

fn abbreviate_logger_name(logger_name: &str, compress: bool) -> String {
    if !compress || logger_name.is_empty() || LOGGER_NAME_WIDTH == 0 {
        return logger_name.to_string();
    }
    let max_width = LOGGER_NAME_WIDTH;
    if logger_name.chars().count() <= max_width {
        return logger_name.to_string();
    }
    let Some(last_dot) = logger_name.rfind('.') else {
        return truncate_tail(logger_name, max_width);
    };
    if last_dot == 0 {
        return truncate_tail(logger_name, max_width);
    }
    let package_part = &logger_name[..last_dot];
    let class_part = &logger_name[last_dot + 1..];
    let segments: Vec<&str> = package_part.split('.').collect();
    let mut segs: Vec<String> = segments.iter().map(|s| (*s).to_string()).collect();
    let mut current = logger_name.to_string();
    loop {
        if current.chars().count() <= max_width {
            return current;
        }
        let Some(i) = segs.iter().position(|s| s.chars().count() > 1) else {
            break;
        };
        let ch = segs[i].chars().next().unwrap_or_default();
        segs[i] = ch.to_string();
        current = format!("{}.{}", segs.join("."), class_part);
    }
    truncate_tail(&current, max_width)
}

fn line_sep() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

fn truncate_tail(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    let skip = count - max;
    s.chars().skip(skip).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclude_package_prefix() {
        let items = vec![XilLogExcludeItem {
            pattern: "com.noise.".to_string(),
            levels: None,
        }];
        assert!(is_excluded(
            XilLogLevel::Info,
            "com.noise.Foo",
            &items
        ));
        assert!(!is_excluded(
            XilLogLevel::Info,
            "com.ok.Foo",
            &items
        ));
    }
}
