# pomo 插件文档

## Plugin 系统概述

pomo 的插件系统基于 `Plugin` trait，通过**事件驱动**的方式响应计时器的生命周期——`Timer` 不直接调用任何具体功能，而是通过 `PluginManager` 广播事件，各插件自行决定如何响应。

支持两种注册方式：
- **静态注册**（编译时）：在 `main.rs` 中 `register(Box::new(plugin))`，适合内置插件
- **动态加载**（运行时）：扫描插件目录，自动加载 `.so` 文件，适合第三方扩展

## Plugin trait

```rust
pub trait Plugin: Send + Sync {
    fn name(&self) -> &'static str;
    fn on_event(&self, event: &TimerEvent);
}
```

- `name()` — 返回插件名称，供调试和日志使用
- `on_event()` — 收到计时器事件时调用，插件内部根据事件类型匹配行为

## TimerEvent 枚举

计时器在每个关键节点广播以下事件：

| 变体 | 字段 | 触发时机 | 语义 |
|---|---|---|---|
| `Started` | `duration_secs: u64` | 倒计时开始 | 可用于记录开始时间、发送通知 |
| `Tick` | `remaining: u64` | 每秒一次 | 剩余秒数、总秒数、进度 (0.0–1.0) |
| | `total: u64` | | |
| | `progress: f64` | | |
| `Completed` | `task: String` | 计时结束 + 用户输入任务 | 用户填写的任务内容 |
| `Cancelled` | — | 用户 Ctrl+C 取消 | 用于清理、取消通知等 |

## PluginManager

```rust
impl PluginManager {
    pub fn new() -> Self;
    pub fn register(&mut self, plugin: Box<dyn Plugin>);
    pub fn dispatch(&self, event: &TimerEvent);
    pub fn load_dynamic(&mut self, path: &Path) -> Result<(), Box<dyn Error>>;
    pub fn load_from_dir(&mut self, dir: &Path);
}
```

- `register()` — 按调用顺序注册静态插件，顺序即事件分发顺序
- `dispatch()` — 向所有已注册插件同步广播事件
- `load_dynamic()` — 从单个 `.so` 文件加载插件
- `load_from_dir()` — 扫描目录，自动加载所有 `.so` / `.dylib` / `.dll` 文件

## 静态插件（编译时注册）

### 1. 创建插件文件

在 `src/plugins/` 下新建一个 Rust 文件，实现 `Plugin` trait：

```rust
// src/plugins/my_plugin.rs
use crate::plugin::{Plugin, TimerEvent};

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn name(&self) -> &'static str {
        "my-plugin"
    }

    fn on_event(&self, event: &TimerEvent) {
        match event {
            TimerEvent::Started { duration_secs } => {
                eprintln!("计时开始：{} 秒", duration_secs);
            }
            TimerEvent::Tick { remaining, progress, .. } => {
                // 每秒触发一次，谨慎使用（可能刷屏）
                if (progress * 100.0) as u32 % 25 == 0 {
                    eprintln!("已完成 {:.0}%", progress * 100.0);
                }
            }
            TimerEvent::Completed { task } => {
                eprintln!("任务完成：{}", task);
            }
            TimerEvent::Cancelled => {
                eprintln!("计时已取消");
            }
        }
    }
}
```

### 2. 导出插件

在 `src/plugins/mod.rs` 中添加模块声明和 `pub use`：

```rust
mod my_plugin;
pub use my_plugin::MyPlugin;
```

### 3. 注册插件

在 `src/main.rs` 的 `main()` 函数中，创建 `PluginManager` 后注册：

```rust
fn main() {
    let mut plugin_manager = PluginManager::new();
    plugin_manager.register(Box::new(BellPlugin));
    plugin_manager.register(Box::new(FileLoggerPlugin));
    plugin_manager.register(Box::new(MyPlugin));  // 新增这一行
    // ...
}
```

## 动态加载（运行时）

### 插件目录

pomo 按以下优先级确定插件目录：

1. CLI 参数 `--plugin-dir <path>`
2. 环境变量 `POMO_PLUGIN_DIR`
3. 默认目录 `~/.pomo/plugins/`

启动时自动扫描目录下所有 `.so`（Linux）/ `.dylib`（macOS）/ `.dll`（Windows），加载失败不会导致主程序崩溃，仅打印警告。

### 编写动态插件

创建一个独立的 `cdylib` crate，使用 `register_plugin!` 宏导出入口：

**Cargo.toml**

```toml
[package]
name = "pomo-my-plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
pomo = { path = "../pomo" }
```

**src/lib.rs**

```rust
use pomo::plugin::{Plugin, TimerEvent};
use pomo::register_plugin;

pub struct MyPlugin;

impl Default for MyPlugin {
    fn default() -> Self { MyPlugin }
}

impl Plugin for MyPlugin {
    fn name(&self) -> &'static str { "my-plugin" }

    fn on_event(&self, event: &TimerEvent) {
        match event {
            TimerEvent::Completed { task } => eprintln!("完成: {}", task),
            _ => {}
        }
    }
}

register_plugin!(MyPlugin);
```

### 编译与安装

```bash
cd my-plugin
cargo build --release
mkdir -p ~/.pomo/plugins
cp target/release/libpomo_my_plugin.so ~/.pomo/plugins/
```

然后运行 `pomo`，插件会自动加载。

### register_plugin! 宏

```rust
#[macro_export]
macro_rules! register_plugin {
    ($plugin_type:ty) => {
        #[no_mangle]
        pub extern "C" fn _plugin_create() -> Box<dyn $crate::plugin::Plugin> {
            Box::<$plugin_type>::default()
        }
    };
}
```

该宏生成一个 `_plugin_create` 函数，pomo 通过 `libloading` 调用此函数获取 `Box<dyn Plugin>`。插件类型必须实现 `Default`。

## 内置插件

| 插件 | 文件 | 监听事件 | 行为 |
|---|---|---|---|
| `BellPlugin` | `plugins/bell.rs` | `Completed` | 通过 `\x07` (BEL) 播放 3 声系统提示音 |
| `FileLoggerPlugin` | `plugins/file_logger.rs` | `Started` / `Completed` / `Cancelled` | 将事件写入 `<缓存目录>/pomo/pomo.log` |

## 插件示例：桌面通知

以下是一个使用 `notify-rust` 发送桌面通知的示例（需添加 `notify-rust` 到 `Cargo.toml`）：

```rust
use notify_rust::Notification;
use crate::plugin::{Plugin, TimerEvent};

pub struct NotifyPlugin;

impl Plugin for NotifyPlugin {
    fn name(&self) -> &'static str {
        "desktop-notify"
    }

    fn on_event(&self, event: &TimerEvent) {
        match event {
            TimerEvent::Started { duration_secs } => {
                Notification::new()
                    .summary("pomo")
                    .body(&format!("开始 {} 分钟倒计时", duration_secs / 60))
                    .show()
                    .ok();
            }
            TimerEvent::Completed { task } => {
                Notification::new()
                    .summary("pomo — 时间到！")
                    .body(task)
                    .show()
                    .ok();
            }
            _ => {}
        }
    }
}
```

## 事件流全景

```
main()
  ├─ 创建 PluginManager，注册插件
  └─ Timer::run()
       ├─ dispatch(Started)
       │
       ├─ loop: dispatch(Tick) × N  ← 每秒一次
       │
       ├─ 用户 Ctrl+C → dispatch(Cancelled)
       │
       └─ 计时结束
            ├─ 用户输入任务 (record_task)
            └─ dispatch(Completed { task })
                 ├─ BellPlugin → 播放提示音
                 ├─ FileLoggerPlugin → 写入日志
                 └─ MyPlugin → ...
```

## 注意事项

- 插件间通过 `PluginManager` 注册顺序间接耦合——先注册的插件先收到事件
- `on_event()` 是同步调用，耗时操作应避免阻塞（可内部 `thread::spawn`）
- `Tick` 事件每秒触发一次，避免在此打印大量输出
- 动态插件必须使用与主程序相同的 Rust 编译器版本编译，以确保 vtable 布局兼容
- 动态插件的类型必须实现 `Default`（`register_plugin!` 宏需要调用它）
- 插件目录不存在不会报错，静默跳过
