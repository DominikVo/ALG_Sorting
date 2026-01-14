use crossterm::{
    cursor,
    style::{Color, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
    ExecutableCommand,
};
use std::io::{stdout, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::sync::atomic::AtomicBool;

pub type Progress = Arc<Mutex<Vec<(String, f32, bool, Duration)>>>;
pub type Cancel = Arc<AtomicBool>;

pub fn draw_tui(progress: &Progress, start: Instant, max: Option<Duration>) {
    let data = progress.lock().unwrap();
    let mut stdout = stdout();
    stdout.execute(Clear(ClearType::All)).unwrap();
    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
    println!("=== Parallel Sorting Progress ===");
    if let Some(max_d) = max {
        println!("Elapsed: {:?} / max {:?}", start.elapsed(), max_d);
    } else {
        println!("Elapsed: {:?}", start.elapsed());
    }
    println!("(✓ = finished)\n");
    for (name, percentage, done, time) in data.iter() {
        let bar_len = 20;
        let filled_len = (bar_len as f32 * percentage).round() as usize;
        let bar = "=".repeat(filled_len) + &"-".repeat(bar_len - filled_len);
        if *done {
            stdout.execute(SetForegroundColor(Color::Green)).unwrap();
            println!("✓ {} [{}] {:>6.2}% ({:?})", name, bar, 100.0_f32.min(percentage * 100.0), time);
        } else {
            stdout.execute(SetForegroundColor(Color::Yellow)).unwrap();
            println!("- {} [{}] {:>6.2}% (running...)", name, bar, percentage * 100.0);
        }
    }
    stdout.execute(ResetColor).unwrap();
    stdout.flush().unwrap();
}
