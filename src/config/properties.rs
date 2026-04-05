use crate::entity::XilLogExcludeItem;
use crate::level::XilLogLevel;
use crate::util::container::container_id;
use std::collections::{HashMap, HashSet};

const DEFAULT_CHARSET: &str = "UTF-8";
const DEFAULT_DATE_FORMAT: &str = "yyyy-MM-dd HH:mm:ss.SSS";
const DEFAULT_PATH: &str = ".";
const DEFAULT_FILE_PREFIX: &str = "app";
const DEFAULT_WRITE_FLUSH_INTERVAL: usize = 1;

/// Flat key → value map (keys without `log.` prefix), matching Java `XilLogPropertiesConfig`.
#[derive(Clone, Debug)]
pub struct XilLogPropertiesConfig {
    props: HashMap<String, String>,
    pub(crate) path: String,
    pub(crate) file_prefix: String,
    pub(crate) write_flush_interval: usize,
    pub(crate) date_format: String,
    pub(crate) upload_host: String,
    pub(crate) upload_token: String,
    pub(crate) charset: String,
    pub(crate) container_id: String,
    pub(crate) app_name: String,
    pub(crate) color_enabled: bool,
    pub(crate) compress_width: bool,
    pub(crate) exclude: Vec<XilLogExcludeItem>,
}

impl XilLogPropertiesConfig {
    pub fn from_flat_map(props: HashMap<String, String>) -> Self {
        let mut c = Self {
            props,
            path: String::new(),
            file_prefix: String::new(),
            write_flush_interval: DEFAULT_WRITE_FLUSH_INTERVAL,
            date_format: String::new(),
            upload_host: String::new(),
            upload_token: String::new(),
            charset: String::new(),
            container_id: String::new(),
            app_name: String::new(),
            color_enabled: true,
            compress_width: true,
            exclude: Vec::new(),
        };
        c.hydrate();
        c
    }

    fn get(&self, key: &str, default: Option<&str>) -> String {
        self.props
            .get(key)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| default.map(|s| s.to_string()))
            .unwrap_or_default()
    }

    fn hydrate(&mut self) {
        self.path = self.get("path", Some(DEFAULT_PATH));
        self.file_prefix = self.get("file_prefix", Some(DEFAULT_FILE_PREFIX));
        self.write_flush_interval = parse_flush_interval(&self.props);
        self.date_format = self.get("date_format", Some(DEFAULT_DATE_FORMAT));
        self.upload_host = self.get("upload.host", Some(""));
        self.upload_token = self.get("upload.token", Some(""));
        self.charset = self.get("charset", Some(DEFAULT_CHARSET));
        self.container_id = container_id();
        self.app_name = self.get("app_name", Some(""));
        self.color_enabled = parse_color_strict(&self.props);
        self.compress_width = parse_bool_default(
            self.props.get("compress_width").map(|s| s.as_str()),
            true,
        );
        self.exclude = parse_exclude(&self.props);
    }

    pub fn detail_string(&self, level: XilLogLevel) -> String {
        let base = format!("detail.{}.", level_key(level));
        let print = is_true(
            self.props
                .get(&(base.clone() + "print"))
                .map(|s| s.as_str())
                .unwrap_or("true"),
        );
        let write = is_true(
            self.props
                .get(&(base.clone() + "write"))
                .map(|s| s.as_str())
                .unwrap_or("false"),
        );
        let upload = is_true(
            self.props
                .get(&(base + "upload"))
                .map(|s| s.as_str())
                .unwrap_or("false"),
        );
        let mut out = String::new();
        if print {
            out.push_str("print,");
        }
        if write {
            out.push_str("write,");
        }
        if upload {
            out.push_str("upload,");
        }
        if out.ends_with(',') {
            out.pop();
        }
        out
    }
}

fn level_key(level: XilLogLevel) -> &'static str {
    match level {
        XilLogLevel::Trace => "trace",
        XilLogLevel::Debug => "debug",
        XilLogLevel::Info => "info",
        XilLogLevel::Warn => "warn",
        XilLogLevel::Error => "error",
    }
}

/// Match Java `isColorEnabled`: only `"true"` (ignore case) when key is set; blank falls back to default `true`.
fn parse_color_strict(props: &HashMap<String, String>) -> bool {
    let v = props
        .get("color")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("true");
    v.eq_ignore_ascii_case("true")
}

fn is_true(v: &str) -> bool {
    let s = v.trim().to_ascii_lowercase();
    matches!(s.as_str(), "true" | "1" | "yes")
}

fn parse_bool_default(v: Option<&str>, default: bool) -> bool {
    match v {
        None => default,
        Some(s) if s.trim().is_empty() => default,
        Some(s) => {
            let t = s.trim().to_ascii_lowercase();
            if t == "false" {
                false
            } else if is_true(s) {
                true
            } else {
                default
            }
        }
    }
}

fn parse_flush_interval(props: &HashMap<String, String>) -> usize {
    let v = props
        .get("write.flush_interval")
        .or_else(|| props.get("write.batch_size"))
        .map(|s| s.as_str())
        .unwrap_or("");
    if v.trim().is_empty() {
        return DEFAULT_WRITE_FLUSH_INTERVAL;
    }
    v.trim()
        .parse::<usize>()
        .ok()
        .filter(|&n| n > 0)
        .map(|n| n.min(10_000))
        .unwrap_or(DEFAULT_WRITE_FLUSH_INTERVAL)
}

fn parse_exclude(props: &HashMap<String, String>) -> Vec<XilLogExcludeItem> {
    let mut list = Vec::new();
    let mut i = 0usize;
    loop {
        let pattern = props
            .get(&format!("exclude.{i}.pattern"))
            .cloned()
            .unwrap_or_default();
        let pattern = pattern.trim().to_string();
        let pattern = if pattern.is_empty() {
            props
                .get(&format!("exclude.{i}"))
                .cloned()
                .unwrap_or_default()
                .trim()
                .to_string()
        } else {
            pattern
        };
        if pattern.is_empty() {
            break;
        }
        let levels = parse_exclude_levels(props, i);
        list.push(XilLogExcludeItem { pattern, levels });
        i += 1;
    }
    list
}

fn parse_exclude_levels(
    props: &HashMap<String, String>,
    index: usize,
) -> Option<HashSet<XilLogLevel>> {
    let base = format!("exclude.{index}.levels");
    let single = props.get(&base).map(|s| s.as_str()).unwrap_or("");
    if !single.trim().is_empty() {
        let set = parse_level_names(single);
        if !set.is_empty() {
            return Some(set);
        }
    }
    let mut parts = Vec::new();
    let mut j = 0usize;
    loop {
        let v = props
            .get(&format!("{base}.{j}"))
            .map(|s| s.as_str())
            .unwrap_or("");
        if v.trim().is_empty() {
            break;
        }
        parts.push(v.trim());
        j += 1;
    }
    if parts.is_empty() {
        return None;
    }
    let joined = parts.join(",");
    let set = parse_level_names(&joined);
    if set.is_empty() {
        None
    } else {
        Some(set)
    }
}

fn parse_level_names(value: &str) -> HashSet<XilLogLevel> {
    let mut set = HashSet::new();
    for s in value.split(',') {
        let name = s.trim();
        if name.is_empty() {
            continue;
        }
        if let Some(l) = XilLogLevel::parse(name) {
            set.insert(l);
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_defaults_match_java() {
        let mut m = HashMap::new();
        let c = XilLogPropertiesConfig::from_flat_map(m.clone());
        assert_eq!(c.detail_string(XilLogLevel::Info), "print");

        m.insert("detail.info.write".into(), "true".into());
        let c = XilLogPropertiesConfig::from_flat_map(m);
        assert_eq!(c.detail_string(XilLogLevel::Info), "print,write");
    }
}
