//! Tauri 后端：在最早阶段初始化 xilore 日志，再启动 Tauri。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(e) = xilore_log4rust::init() {
        eprintln!("xilore_log4rust::init failed: {e}");
    }
    log::info!("Tauri backend starting (xilore-log4rust active)");
    tauri_app::run();
}

mod tauri_app {
    pub fn run() {
        tauri::Builder::default()
            .setup(|_app| {
                log::debug!("tauri setup complete");
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![greet])
            .run(tauri::generate_context!())
            .expect("error while running tauri application");
    }

    #[tauri::command]
    fn greet(name: &str) -> String {
        log::debug!("greet invoked for name={name:?}");
        format!("Hello, {name}! (see terminal for xilore log line)")
    }
}
