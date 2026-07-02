mod log;
mod plugin;
mod plugins;
mod task;
mod timer;

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use log::{default_log_path, read_history, total_focused_minutes};
use plugin::{PluginManager, TimerEvent};
use plugins::{BellPlugin, FileLoggerPlugin};
use task::record_task;
use timer::Timer;

const DEFAULT_DURATION_MINS: u64 = 25;
const DEFAULT_HISTORY_LINES: usize = 20;
const VERSION: &str = env!("CARGO_PKG_VERSION");

enum Action {
    Run,
    ShowHelp,
    ShowDoc,
    ShowVersion,
    ShowHistory,
}

struct Config {
    action: Action,
    duration_mins: u64,
    plugin_dir: Option<PathBuf>,
    history_lines: usize,
}

fn parse_args(args: &[String]) -> Config {
    let mut duration_mins: Option<u64> = None;
    let mut plugin_dir: Option<PathBuf> = None;
    let mut history_lines = DEFAULT_HISTORY_LINES;
    let mut action = Action::Run;
    let mut i = 1;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                action = Action::ShowHelp;
                break;
            }
            "-v" | "--version" => {
                action = Action::ShowVersion;
                break;
            }
            "--doc" => {
                action = Action::ShowDoc;
                break;
            }
            "--history" => {
                action = Action::ShowHistory;
            }
            "-n" | "--lines" => {
                i += 1;
                if i < args.len() {
                    if let Ok(n) = args[i].parse::<usize>() {
                        history_lines = n;
                    }
                }
            }
            "-d" | "--duration" => {
                i += 1;
                if i < args.len() {
                    if let Ok(m) = args[i].parse::<u64>() {
                        if m > 0 {
                            duration_mins = Some(m);
                        }
                    }
                }
                if duration_mins.is_none() {
                    eprintln!("错误: -d/--duration 需要一个正整数（分钟数）");
                }
            }
            "--plugin-dir" => {
                i += 1;
                if i < args.len() {
                    plugin_dir = Some(PathBuf::from(&args[i]));
                }
            }
            other => {
                if let Ok(m) = other.parse::<u64>() {
                    if m > 0 && duration_mins.is_none() {
                        duration_mins = Some(m);
                    }
                }
            }
        }
        i += 1;
    }

    Config {
        action,
        duration_mins: duration_mins.unwrap_or(DEFAULT_DURATION_MINS),
        plugin_dir,
        history_lines,
    }
}

fn print_help() {
    println!(
        "pomo — 番茄工作法倒计时工具\n\
         \n\
         用法: pomo [选项] [分钟数]\n\
         \n\
         选项:\n\
           -h, --help                显示此帮助信息\n\
           -v, --version             显示版本号\n\
               --doc                 显示插件开发文档摘要\n\
           -d, --duration <分钟>     设置倒计时分钟数（默认 25）\n\
               --history             查看历史完成记录\n\
           -n, --lines <数量>         指定显示条数（默认 20）\n\
               --plugin-dir <路径>   动态插件目录\n\
         \n\
         示例:\n\
           pomo                    25 分钟倒计时\n\
           pomo 30                 30 分钟倒计时\n\
           pomo -d 15              15 分钟倒计时\n\
           pomo --history          查看最近完成的任务\n\
           pomo --history -n 50    查看最近 50 条任务"
    );
}

fn print_doc() {
    println!(
        "pomo 插件系统文档\n\
         \n\
         Plugin trait:\n\
           fn name(&self) -> &'static str;\n\
           fn on_event(&self, event: &TimerEvent);\n\
         \n\
         TimerEvent:\n\
           Started {{ duration_secs }}  倒计时开始\n\
           Tick {{ remaining, total, progress }}  每秒触发\n\
           Completed {{ task }}         计时结束 + 任务\n\
           Cancelled                    用户取消\n\
         \n\
         PluginManager:\n\
           register(plugin)             注册静态插件\n\
           load_dynamic(path)           加载 .so 动态插件\n\
           load_from_dir(dir)           扫描目录自动加载\n\
         \n\
         动态插件:\n\
           独立 cdylib crate, 使用 register_plugin!(Type) 导出\n\
           register_plugin! 自动生成 _plugin_create() 入口\n\
           放入缓存目录 pomo/plugins/ 即可自动加载\n\
         \n\
         详细文档: https://github.com  (PLUGINS.md)"
    );
}

fn print_history(config: &Config) {
    let log_path = default_log_path();
    let entries = read_history(&log_path);

    if entries.is_empty() {
        println!("暂无历史记录。");
        return;
    }

    let count = if config.history_lines == 0 {
        entries.len()
    } else {
        config.history_lines.min(entries.len())
    };
    let start = entries.len().saturating_sub(count);

    for (i, (ts, task)) in entries.iter().enumerate().skip(start) {
        let short_ts = if ts.len() >= 16 { &ts[..16] } else { ts };
        println!("#{:<4} {}  {}", i + 1, short_ts, task);
    }

    let total_mins = total_focused_minutes(&log_path);
    let total_hours = total_mins / 60;

    match total_hours {
        h if h >= 100 => println!(
            "\n🎉 你已经完成了 {} 小时的专注时间！惊人的毅力，继续保持！",
            total_hours
        ),
        h if h >= 50 => println!(
            "\n💪 你已经完成了 {} 小时的专注时间，了不起！",
            total_hours
        ),
        h if h >= 10 => println!(
            "\n🔥 你已经完成了 {} 小时的专注时间，很不错的开始！",
            total_hours
        ),
        _ => {}
    }
}

fn resolve_plugin_dir(config: &Config) -> PathBuf {
    if let Some(ref dir) = config.plugin_dir {
        return dir.clone();
    }
    if let Ok(dir) = env::var("POMO_PLUGIN_DIR") {
        return PathBuf::from(dir);
    }
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pomo")
        .join("plugins")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = parse_args(&args);

    match config.action {
        Action::ShowHelp => {
            print_help();
            return;
        }
        Action::ShowVersion => {
            println!("pomo v{}", VERSION);
            return;
        }
        Action::ShowDoc => {
            print_doc();
            return;
        }
        Action::ShowHistory => {
            print_history(&config);
            return;
        }
        Action::Run => {}
    }

    let duration = config.duration_mins * 60;

    let mut plugin_manager = PluginManager::new();
    plugin_manager.register(Box::new(BellPlugin));
    plugin_manager.register(Box::new(FileLoggerPlugin));

    let plugin_dir = resolve_plugin_dir(&config);
    plugin_manager.load_from_dir(&plugin_dir);

    eprint!("\x1b[2J\x1b[H");
    let _ = io::stderr().flush();

    println!(
        "🍅 开始 {} 分钟倒计时 (Ctrl+C 取消)\n",
        config.duration_mins
    );

    let timer = Timer::new(duration);
    let completed = timer.run(&plugin_manager);
    if !completed {
        return;
    }

    println!();
    let task = record_task(config.duration_mins);

    plugin_manager.dispatch(&TimerEvent::Completed { task });

    println!("\n✅ 任务已记录。");
}
