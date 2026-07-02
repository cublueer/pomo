use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::plugin::{PluginManager, TimerEvent};

pub fn format_time(total_seconds: u64) -> String {
    let mins = total_seconds / 60;
    let secs = total_seconds % 60;
    format!("{:02}:{:02}", mins, secs)
}

pub struct Timer {
    pub duration: u64,
}

impl Timer {
    pub fn new(duration: u64) -> Self {
        Timer { duration }
    }

    pub fn run(&self, plugin_manager: &PluginManager) -> bool {
        let running = Arc::new(AtomicBool::new(true));
        let r = running.clone();

        ctrlc::set_handler(move || {
            r.store(false, Ordering::SeqCst);
        })
        .expect("无法设置 Ctrl+C 处理器");

        eprint!("\x1b[?25l");

        plugin_manager.dispatch(&TimerEvent::Started {
            duration_secs: self.duration,
        });

        for remaining in (0..=self.duration).rev() {
            if !running.load(Ordering::SeqCst) {
                eprint!("\x1b[?25h\r\n计时已取消。\n");
                plugin_manager.dispatch(&TimerEvent::Cancelled);
                return false;
            }

            let _ = io::stderr().flush();

            let bar_width = 30;
            let progress = (self.duration - remaining) as f64 / self.duration as f64;
            let filled = (progress * bar_width as f64) as usize;
            let bar: String = std::iter::repeat("█")
                .take(filled)
                .chain(std::iter::repeat("░").take(bar_width - filled))
                .collect();

            eprint!(
                "\r  ⏳ {}  [{}]  {:3}%  ",
                format_time(remaining),
                bar,
                (progress * 100.0) as u32,
            );
            let _ = io::stderr().flush();

            plugin_manager.dispatch(&TimerEvent::Tick {
                remaining,
                total: self.duration,
                progress,
            });

            if remaining > 0 {
                thread::sleep(Duration::from_secs(1));
            }
        }

        eprint!("\r  ⏰ 时间到！  [{}]  100%  \n", "█".repeat(30));
        let _ = io::stderr().flush();
        eprint!("\x1b[?25h");
        true
    }
}
