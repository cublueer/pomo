use std::io::{self, Write};

pub fn record_task(mins: u64) -> String {
    loop {
        print!("过去 {} 分钟你完成了什么？\n> ", mins);
        let _ = io::stdout().flush();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("无法读取输入");

        let trimmed = input.trim().to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
        println!("请输入任务描述（不能为空）。\n");
    }
}
