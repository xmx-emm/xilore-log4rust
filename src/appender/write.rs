use crate::config::XilLogConfig;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

const BUFFER_SIZE: usize = 65536;

enum WriteCmd {
    Line(String),
    Stop,
}

pub struct XilLogWriteAppender {
    tx: Sender<WriteCmd>,
    join: Arc<Mutex<Option<JoinHandle<()>>>>,
    stopped: Arc<AtomicBool>,
}

impl XilLogWriteAppender {
    pub fn new<C: XilLogConfig + ?Sized>(cfg: &C) -> Self {
        let path = cfg.path().to_string();
        let file_prefix = cfg.file_prefix().to_string();
        let flush_interval = cfg.write_flush_interval().max(1);

        let (tx, rx) = mpsc::channel::<WriteCmd>();
        let join = thread::spawn(move || write_worker(rx, path, file_prefix, flush_interval));

        Self {
            tx,
            join: Arc::new(Mutex::new(Some(join))),
            stopped: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn append(&self, basic_log: &str) {
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        let _ = self.tx.send(WriteCmd::Line(basic_log.to_string()));
    }

    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = self.tx.send(WriteCmd::Stop);
        if let Ok(mut g) = self.join.lock() {
            if let Some(h) = g.take() {
                let _ = h.join();
            }
        }
    }
}

fn write_worker(rx: Receiver<WriteCmd>, path: String, file_prefix: String, flush_interval: usize) {
    let mut current_date = String::new();
    let mut writer: Option<BufWriter<std::fs::File>> = None;
    let mut written_since_flush = 0usize;

    let reopen = |date: &str, path: &str, prefix: &str| -> Option<BufWriter<std::fs::File>> {
        let dir = Path::new(path);
        if !dir.exists() {
            let _ = fs::create_dir_all(dir);
        }
        let file_name = format!("{prefix}{date}.log");
        let p: PathBuf = dir.join(file_name);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&p)
            .ok()?;
        Some(BufWriter::with_capacity(BUFFER_SIZE, file))
    };

    while let Ok(cmd) = rx.recv() {
        match cmd {
            WriteCmd::Stop => {
                if let Some(mut w) = writer.take() {
                    let _ = w.flush();
                }
                break;
            }
            WriteCmd::Line(line) => {
                let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                if today != current_date {
                    if let Some(mut w) = writer.take() {
                        let _ = w.flush();
                    }
                    current_date = today.clone();
                    writer = reopen(&today, &path, &file_prefix);
                    written_since_flush = 0;
                }
                if writer.is_none() {
                    writer = reopen(&current_date, &path, &file_prefix);
                    written_since_flush = 0;
                }
                if let Some(ref mut w) = writer {
                    let _ = writeln!(w, "{line}");
                    written_since_flush += 1;
                    if written_since_flush >= flush_interval {
                        let _ = w.flush();
                        written_since_flush = 0;
                    }
                }
            }
        }
    }

    if let Some(mut w) = writer {
        let _ = w.flush();
    }
}

impl Drop for XilLogWriteAppender {
    fn drop(&mut self) {
        self.shutdown();
    }
}
