# Tauri 示例（xilore-log4rust）

在 Tauri 后端启动时调用 `xilore_log4rust::init()`，与 `log` 宏配合使用；配置文件放在本目录（`npm run tauri dev` 时的当前工作目录一般为 `examples/tauri-app`）。

## 前置条件

- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/)（建议 18+）

## 运行

```bash
cd examples/tauri-app
npm install
npm run tauri:dev
```

点击页面上的按钮会触发 `#[tauri::command]`，后端会打一条 `log::debug!`，可在运行 `tauri dev` 的终端里看到 xilore 格式输出。

## 从仓库根目录检查后端能否编译

（需已配置 workspace）

```bash
cargo check -p xilore-tauri-example
```

## 配置

可复制或修改本目录下的 `xilore.yml`（日志目录默认为相对路径 `./logs`）。
