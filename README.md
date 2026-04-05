# xilore-log4rust

Rust 日志库，配置键、加载优先级与输出形态对齐 Java 项目 **xilore-log4j**（本地参考仓库或团队私服中的同名模块）。

## 特性

- 配置文件（工作目录）：`xilore.yml` → `xilore.json` → `xilore.properties`
- 环境变量覆盖：键名（不区分大小写）以 `log.` 开头，语义与 Java 侧 `log.*` System Properties 类似
- 三种输出：`print`（控制台）、`write`（按日滚动文件）、`upload`（HTTP PUT JSON）
- 默认启用 **`log`** crate 集成（可用 `--no-default-features` 关闭）

## 快速开始

```toml
[dependencies]
xilore-log4rust = "0.1"
log = "0.4"
```

```rust
use log::info;
use xilore_log4rust::init;

fn main() -> Result<(), log::SetLoggerError> {
    init()?;
    info!("hello");
    Ok(())
}
```

直接使用门面（不依赖 `log` 宏时）：

```rust
use xilore_log4rust::XilLogger;

let log = XilLogger::get_logger(module_path!());
log.info("hello");
```

## 配置文件

将 `xilore.yml` / `xilore.json` / `xilore.properties` 放在**进程当前工作目录**（与 Java 的 classpath 根目录不同，部署时注意）。

配置示例与键说明与 xilore-log4j 的 README 一致（`log.path`、`log.detail.*`、`log.exclude` 等）。Rust 侧不实现 JULI 桥接，`jul_bridge_enabled` 无效果。

## Tauri 示例

仓库内提供最小可运行示例：[examples/tauri-app](examples/tauri-app)（Vite + Tauri 2）。在后端 `main` 中调用 `xilore_log4rust::init()` 后使用 `log` 宏即可。

```bash
cd examples/tauri-app
npm install
npm run tauri:dev
```

从仓库根目录仅编译后端（需已解析依赖）：

```bash
cargo check -p xilore-tauri-example
```

## 与 Java 的差异摘要

| 项目 | Java | Rust |
|------|------|--------|
| 配置位置 | classpath 根 | 当前工作目录（可用 `load_from_dir`） |
| 覆盖 | `log.*` 系统属性 | 环境变量 `log.*` |
| 行号 | 栈扫描 | `log` 集成使用 `Record::line()` |
| 进程退出 | ShutdownHook | 可调用 `shutdown_if_present()`；首次加载会尝试注册 `ctrlc` 处理函数 |

## 许可证

MIT
