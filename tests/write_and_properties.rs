use std::collections::HashMap;
use std::fs;
use tempfile::tempdir;
use xilore_log4rust::loader::{load_properties_text, normalize_key};
use xilore_log4rust::{XilLogLevel, XilLogPropertiesConfig, XilLogRunner};

#[test]
fn properties_flat_keys() {
    let mut m = HashMap::new();
    load_properties_text("log.path=/tmp/x\nlog.file_prefix=p", &mut m);
    assert_eq!(m.get("path").map(String::as_str), Some("/tmp/x"));
    assert_eq!(normalize_key("log.file_prefix"), "file_prefix");
}

#[test]
fn write_appender_creates_daily_file() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().to_string_lossy().into_owned();
    let mut m = HashMap::new();
    m.insert("path".into(), path);
    m.insert("file_prefix".into(), "t".into());
    m.insert("detail.info.print".into(), "false".into());
    m.insert("detail.info.write".into(), "true".into());
    let cfg = XilLogPropertiesConfig::from_flat_map(m);
    let runner = XilLogRunner::new(cfg);
    runner.log(
        XilLogLevel::Info,
        "com.example.App",
        "hello-file",
        None,
        Some(10),
    );
    runner.shutdown();

    let log_path = fs::read_dir(dir.path())
        .expect("read_dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('t') && n.ends_with(".log"))
        })
        .expect("daily log file");
    let content = fs::read_to_string(&log_path).expect("log file");
    assert!(
        content.contains("hello-file"),
        "expected message in file: {content:?}"
    );
}
