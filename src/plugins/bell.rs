use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use crate::plugin::{Plugin, TimerEvent};

pub struct BellPlugin;

impl Plugin for BellPlugin {
    fn name(&self) -> &'static str {
        "bell"
    }

    fn on_event(&self, event: &TimerEvent) {
        if let TimerEvent::Completed { .. } = event {
            for _ in 0..3 {
                let _ = io::stderr().write_all(b"\x07");
                let _ = io::stderr().flush();
                thread::sleep(Duration::from_millis(300));
            }
        }
    }
}
