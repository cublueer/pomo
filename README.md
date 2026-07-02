# pomo

番茄工作法倒计时工具 — Rust 编写的极简 CLI 计时器。
启动倒计时、实时进度条、时间到提示音、记录任务完成情况。

## 功能

- 25 分钟倒计时（可自定义分钟数）
- 实时进度条 + 百分比显示
- 时间到自动播放系统提示音
- 记录每次完成的任务（含时间戳）
- 跨平台日志存储（Linux/macOS/Windows 缓存目录）
- 插件系统 — 支持静态注册与动态 `.so` 加载
- Ctrl+C 优雅取消

## 安装

### 前置条件

- [Rust](https://www.rust-lang.org/tools/install) 1.80+

### 从源码构建

```bash
git clone https://github.com/cublueer/pomo
cd pomo
cargo build --release
```

编译产物位于 `target/release/pomo`（Linux/macOS）或 `target\release\pomo.exe`（Windows）。

**Linux** — 建议将二进制文件复制到 PATH 中：

```bash
sudo cp target/release/pomo /usr/local/bin/
```

**Windows** — 建议将 `pomo.exe` 所在目录添加到 PATH 环境变量，或复制到 `%USERPROFILE%\AppData\Local\Programs\pomo\` 并添加该路径到 PATH。

## 用法

```
pomo [选项] [分钟数]
```

| 选项 | 说明 |
|---|---|
| `-h`, `--help` | 显示帮助信息 |
| `-v`, `--version` | 显示版本号 |
| `--doc` | 显示插件开发文档摘要 |
| `-d`, `--duration <分钟>` | 设置倒计时分钟数（默认 25） |
| `--plugin-dir <路径>` | 动态插件目录 |

### 示例

```bash
pomo               # 25 分钟倒计时
pomo 30            # 30 分钟倒计时
pomo -d 15         # 15 分钟倒计时
pomo --doc         # 查看插件文档
pomo --plugin-dir ./my-plugins  # 自定义插件目录
```

计时结束后输入你完成的任务，自动记录到日志文件中。

## 插件系统

pomo 支持编译时静态注册和运行时动态加载两种插件方式。

```rust
use pomo::plugin::{Plugin, TimerEvent};

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn name(&self) -> &'static str { "my-plugin" }

    fn on_event(&self, event: &TimerEvent) {
        match event {
            TimerEvent::Started { duration_secs } => { /* ... */ }
            TimerEvent::Tick { remaining, progress, .. } => { /* ... */ }
            TimerEvent::Completed { task } => { /* ... */ }
            TimerEvent::Cancelled => { /* ... */ }
        }
    }
}
```

动态插件使用 `register_plugin!` 宏导出入口，编译为 `cdylib` 后放入插件目录即可自动加载。

详见 **[PLUGINS.md](PLUGINS.md)**。

## 日志

| 平台 | 日志路径 |
|---|---|
| Linux | `~/.cache/pomo/pomo.log` |
| macOS | `~/Library/Caches/pomo/pomo.log` |
| Windows | `%LOCALAPPDATA%\pomo\pomo.log` |

每次启动、完成、取消计时均追加记录，格式为 `[时间戳] 内容`。

## 许可

MIT — 详见 [LICENSE](LICENSE)
