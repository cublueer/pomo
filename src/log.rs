use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn default_log_path() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pomo")
        .join("pomo.log")
}

pub fn format_timestamp(now: SystemTime) -> String {
    let secs = now
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();

    let days = secs / 86400;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;
    let seconds = time_of_day % 60;

    let year = 1970 + (days / 365);
    let day_of_year = days % 365;
    let mut month = 1u32;
    let mut day = day_of_year as u32 + 1;
    let month_days: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for &md in &month_days {
        if day <= md {
            break;
        }
        day -= md;
        month += 1;
    }

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year, month, day, hours, minutes, seconds
    )
}

pub fn append_to_file(path: &PathBuf, line: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("无法打开日志文件");

    file.write_all(line.as_bytes())
        .expect("无法写入日志文件");
}

pub fn read_history(log_path: &Path) -> Vec<(String, String)> {
    let file = match fs::File::open(log_path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    let reader = io::BufReader::new(file);
    let mut entries: Vec<(String, String)> = Vec::new();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        if !line.starts_with('[') {
            continue;
        }
        if let Some(end) = line.find("] ") {
            let timestamp = line[1..end].to_string();
            let content = line[end + 2..].to_string();
            if content.contains("开始倒计时") || content.contains("计时已取消") {
                continue;
            }
            entries.push((timestamp, content));
        }
    }

    entries
}

pub fn total_focused_minutes(log_path: &Path) -> u64 {
    let file = match fs::File::open(log_path) {
        Ok(f) => f,
        Err(_) => return 0,
    };

    let reader = io::BufReader::new(file);
    let mut total = 0u64;
    let mut pending_mins: Option<u64> = None;

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => continue,
        };
        if !line.starts_with('[') || line.find("] ").is_none() {
            continue;
        }

        let content = &line[line.find("] ").unwrap() + 2..];

        if let Some(rest) = content.strip_prefix("开始倒计时 (") {
            if let Some(end) = rest.find(')') {
                if let Ok(mins) = rest[..end].parse::<u64>() {
                    pending_mins = Some(mins);
                    continue;
                }
            }
        }

        if content.contains("计时已取消") {
            pending_mins = None;
            continue;
        }

        if let Some(mins) = pending_mins.take() {
            total += mins;
        }
    }

    total
}
