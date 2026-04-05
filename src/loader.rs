use crate::config::XilLogPropertiesConfig;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Once;

static REGISTER_SHUTDOWN: Once = Once::new();

/// Normalize config keys: strip `log.` / `xilore.log.` prefix (ASCII lower case).
pub fn normalize_key(key: &str) -> String {
    let k = key.trim().to_ascii_lowercase();
    if let Some(r) = k.strip_prefix("log.") {
        r.to_string()
    } else if let Some(r) = k.strip_prefix("xilore.log.") {
        r.to_string()
    } else {
        k
    }
}

/// Load `xilore.yml` → `xilore.json` → `xilore.properties` from `dir`, then merge `log.*` environment variables.
pub fn load_from_dir(dir: impl AsRef<Path>) -> XilLogPropertiesConfig {
    let dir = dir.as_ref();
    let mut map = HashMap::new();

    let yml = dir.join("xilore.yml");
    if yml.is_file() {
        if let Ok(text) = fs::read_to_string(&yml) {
            if merge_yaml_or_json_text(&text, true, &mut map) {
                merge_env(&mut map);
                return finish_load(map);
            }
        }
    }

    let json_path = dir.join("xilore.json");
    if json_path.is_file() {
        if let Ok(text) = fs::read_to_string(&json_path) {
            if merge_yaml_or_json_text(&text, false, &mut map) {
                merge_env(&mut map);
                return finish_load(map);
            }
        }
    }

    let prop_path = dir.join("xilore.properties");
    if prop_path.is_file() {
        if let Ok(text) = fs::read_to_string(&prop_path) {
            load_properties_text(&text, &mut map);
        }
    }

    merge_env(&mut map);
    finish_load(map)
}

/// Load from the process current directory (`.`).
pub fn load() -> XilLogPropertiesConfig {
    load_from_dir(".")
}

fn finish_load(map: HashMap<String, String>) -> XilLogPropertiesConfig {
    register_shutdown_hook_once();
    XilLogPropertiesConfig::from_flat_map(map)
}

/// Register a one-time `ctrlc` handler that flushes appenders (best-effort parity with Java shutdown hook).
pub fn register_shutdown_hook_once() {
    REGISTER_SHUTDOWN.call_once(|| {
        let _ = ctrlc::set_handler(|| {
            crate::logger::shutdown_if_present();
        });
    });
}

fn merge_yaml_or_json_text(content: &str, prefer_yaml: bool, map: &mut HashMap<String, String>) -> bool {
    if prefer_yaml {
        if let Ok(v) = serde_yaml::from_str::<Value>(content) {
            flatten_value("", &v, map);
            return true;
        }
    }
    if let Ok(v) = serde_json::from_str::<Value>(content) {
        flatten_value("", &v, map);
        return true;
    }
    if prefer_yaml {
        if let Ok(v) = serde_json::from_str::<Value>(content) {
            flatten_value("", &v, map);
            return true;
        }
    }
    false
}

pub(crate) fn flatten_value(prefix: &str, v: &Value, out: &mut HashMap<String, String>) {
    let Some(obj) = v.as_object() else {
        return;
    };
    for (k, val) in obj {
        let seg = k.to_ascii_lowercase();
        let key = if prefix.is_empty() {
            seg.clone()
        } else {
            format!("{prefix}{seg}")
        };
        match val {
            Value::Object(sub) => {
                flatten_value(&format!("{key}."), &Value::Object(sub.clone()), out);
            }
            Value::Array(arr) => {
                for (i, item) in arr.iter().enumerate() {
                    let sub_key = format!("{key}.{i}");
                    match item {
                        Value::Object(o) => {
                            flatten_value(
                                &format!("{sub_key}."),
                                &Value::Object(o.clone()),
                                out,
                            );
                        }
                        _ => {
                            if let Some(s) = json_scalar_string(item) {
                                out.insert(normalize_key(&sub_key), s);
                            }
                        }
                    }
                }
            }
            _ => {
                if let Some(s) = json_scalar_string(val) {
                    out.insert(normalize_key(&key), s);
                }
            }
        }
    }
}

fn json_scalar_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Null => Some(String::new()),
        _ => None,
    }
}

/// Parse Java-style `.properties` content into the same flat map as file loading (`log.` prefix optional per line).
pub fn load_properties_text(text: &str, map: &mut HashMap<String, String>) {
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let mut key = k.trim().to_ascii_lowercase();
        if !key.starts_with("log.") {
            key = format!("log.{key}");
        }
        map.insert(normalize_key(&key), v.trim().to_string());
    }
}

/// Merge environment variables whose names (ASCII-lowercased) start with `log.` into the flat map.
pub fn merge_env(map: &mut HashMap<String, String>) {
    for (k, v) in std::env::vars() {
        let kl = k.to_ascii_lowercase();
        if kl.starts_with("log.") {
            map.insert(normalize_key(&kl), v.trim().to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_nested_log() {
        let j = serde_json::json!({
            "log": {
                "path": "/tmp",
                "detail": { "info": { "write": true } }
            }
        });
        let mut m = HashMap::new();
        flatten_value("", &j, &mut m);
        assert_eq!(m.get("path").map(String::as_str), Some("/tmp"));
        assert_eq!(m.get("detail.info.write").map(String::as_str), Some("true"));
    }

    #[test]
    fn normalize_strips_log_prefix() {
        assert_eq!(normalize_key("log.upload.host"), "upload.host");
    }
}
