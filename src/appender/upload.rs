use crate::config::XilLogConfig;
use crate::entity::XilLogEntity;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

enum UploadCmd {
    Entity(XilLogEntity),
    Stop,
}

pub struct XilLogUploadAppender {
    tx: Sender<UploadCmd>,
    join: Arc<Mutex<Option<JoinHandle<()>>>>,
    stopped: Arc<AtomicBool>,
}

impl XilLogUploadAppender {
    pub fn new<C: XilLogConfig + ?Sized>(cfg: &C) -> Self {
        let host = cfg.upload_host().to_string();
        let token = cfg.upload_token().to_string();
        let (tx, rx) = mpsc::channel();
        let join = thread::spawn(move || upload_worker(rx, host, token));
        Self {
            tx,
            join: Arc::new(Mutex::new(Some(join))),
            stopped: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn append(&self, entity: XilLogEntity) {
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        let _ = self.tx.send(UploadCmd::Entity(entity));
    }

    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = self.tx.send(UploadCmd::Stop);
        if let Ok(mut g) = self.join.lock() {
            if let Some(h) = g.take() {
                let _ = h.join();
            }
        }
    }
}

fn upload_worker(rx: Receiver<UploadCmd>, upload_host: String, upload_token: String) {
    while let Ok(cmd) = rx.recv() {
        match cmd {
            UploadCmd::Stop => break,
            UploadCmd::Entity(e) => {
                if upload_host.trim().is_empty() {
                    continue;
                }
                let mut path = if upload_host.ends_with('/') {
                    format!("{upload_host}receive")
                } else {
                    format!("{upload_host}/receive")
                };
                if !upload_token.trim().is_empty() {
                    path = format!("{path}?token={}", urlencode_token(&upload_token));
                }
                let json = to_json(&e);
                let _ = ureq::put(&path)
                    .set("Content-Type", "application/json; charset=UTF-8")
                    .timeout(Duration::from_secs(10))
                    .send_string(&json);
            }
        }
    }
}

fn urlencode_token(s: &str) -> String {
    s.replace(' ', "%20")
}

fn to_json(e: &XilLogEntity) -> String {
    let mut sb = String::new();
    sb.push('{');
    sb.push_str(&format!("\"level\":\"{}\",", escape_json(e.level.name())));
    sb.push_str(&format!("\"message\":\"{}\",", escape_json(&e.message)));
    sb.push_str(&format!("\"timestamp\":{},", e.timestamp_ms));
    sb.push_str(&format!(
        "\"timestampIso\":\"{}\",",
        escape_json(e.timestamp_iso())
    ));
    sb.push_str(&format!("\"threadName\":\"{}\",", escape_json(&e.thread_name)));
    sb.push_str(&format!("\"loggerName\":\"{}\",", escape_json(&e.logger_name)));
    sb.push_str(&format!("\"appName\":\"{}\",", escape_json(&e.app_name)));
    sb.push_str(&format!(
        "\"containerId\":\"{}\",",
        escape_json(&e.container_id)
    ));
    sb.push_str(&format!("\"basicLog\":\"{}\"", escape_json(&e.basic_log)));
    if let Some(ref st) = e.throwable_stack_trace {
        if !st.is_empty() {
            sb.push_str(&format!(",\"throwableStackTrace\":\"{}\"", escape_json(st)));
        }
    }
    sb.push('}');
    sb
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_json_quotes() {
        assert_eq!(escape_json("a\"b"), "a\\\"b");
    }
}

impl Drop for XilLogUploadAppender {
    fn drop(&mut self) {
        self.shutdown();
    }
}
