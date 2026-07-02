use std::time::SystemTime;

use crate::log::{append_to_file, default_log_path, format_timestamp};
use crate::plugin::{Plugin, TimerEvent};

pub struct FileLoggerPlugin;

impl Plugin for FileLoggerPlugin {
    fn name(&self) -> &'static str {
        "file-logger"
    }

    fn on_event(&self, event: &TimerEvent) {
        let timestamp = format_timestamp(SystemTime::now());
        let path = default_log_path();

        match event {
            TimerEvent::Started { duration_secs } => {
                let entry = format!(
                    "[{}] 开始倒计时 ({} 分钟)\n",
                    timestamp,
                    duration_secs / 60
                );
                append_to_file(&path, &entry);
            }
            TimerEvent::Completed { task } => {
                let entry = format!("[{}] {}\n", timestamp, task);
                append_to_file(&path, &entry);
            }
            TimerEvent::Cancelled => {
                let entry = format!("[{}] 计时已取消\n", timestamp);
                append_to_file(&path, &entry);
            }
            _ => {}
        }
    }
}
