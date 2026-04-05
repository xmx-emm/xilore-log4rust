use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

const DOCKER_ENV_FILE: &str = "/.dockerenv";
const CGROUP_FILE: &str = "/proc/self/cgroup";

/// Match Java `XilLogContainerIdUtil.getContainerId`.
pub fn container_id() -> String {
    if !Path::new(DOCKER_ENV_FILE).exists() {
        return env_fallback();
    }
    let file = match File::open(CGROUP_FILE) {
        Ok(f) => f,
        Err(_) => return "unknown".to_string(),
    };
    let reader = BufReader::new(file);
    let mut last_line = String::new();
    for line in reader.lines().map_while(Result::ok) {
        last_line = line;
    }
    if last_line.is_empty() {
        return "unknown".to_string();
    }
    let id = last_line
        .rsplit_once('/')
        .map(|(_, tail)| tail.trim())
        .unwrap_or_else(|| last_line.trim());
    if id.is_empty() {
        "unknown".to_string()
    } else {
        id.to_string()
    }
}

fn env_fallback() -> String {
    if let Ok(v) = std::env::var("CONTAINER_ID") {
        let t = v.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    if let Ok(v) = std::env::var("HOSTNAME") {
        let t = v.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    String::new()
}
