use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
    ExecutableCommand,
};
use std::fs;
use std::io::{stdin, stdout, Write};
use std::path::PathBuf;
use std::time::Duration;

/// List candidate files and allow arrow navigation + Enter to choose.
/// Then prompt for max runtime in seconds (0 = no limit).
pub fn choose_file_and_runtime() -> Option<(String, Option<Duration>)> {
    let mut candidates: Vec<PathBuf> = vec![];

    // Add files in current directory
    if let Ok(entries) = fs::read_dir(".") {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                candidates.push(p);
            }
        }
    }

    // Add files in project-local "downloads" folder
    let downloads_path = PathBuf::from("./downloads");
    if downloads_path.exists() && downloads_path.is_dir() {
        if let Ok(entries) = fs::read_dir(&downloads_path) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file() {
                    candidates.push(p);
                }
            }
        }
    }

    // fallback to manual entry if no candidates
    if candidates.is_empty() {
        println!("No files found in current directory or ./downloads.");
        println!("Enter path to file to sort (or empty to cancel):");
        let mut buf = String::new();
        stdin().read_line(&mut buf).ok()?;
        let s = buf.trim();
        if s.is_empty() {
            return None;
        }
        return Some((s.to_string(), prompt_runtime()));
    }

    // Interactive selection with arrow keys
    let mut index: usize = 0;
    enable_raw_mode().ok();
    loop {
        let mut out = stdout();
        out.execute(Clear(ClearType::All)).ok();
        println!("Select file to sort (use Up/Down, Enter to choose, Esc to cancel):\n");

        for (i, p) in candidates.iter().enumerate() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or_default();
            if i == index {
                println!("> {}", name);
            } else {
                println!("  {}", name);
            }
        }

        // Wait for an event
        if let Ok(true) = event::poll(Duration::from_millis(200)) {
            if let Ok(Event::Key(key)) = event::read() {
                match key.code {
                    KeyCode::Up => {
                        if index > 0 { index -= 1; }
                    }
                    KeyCode::Down => {
                        if index + 1 < candidates.len() { index += 1; }
                    }
                    KeyCode::Enter => {
                        disable_raw_mode().ok();
                        let chosen = candidates[index].to_string_lossy().to_string();
                        return Some((chosen, prompt_runtime()));
                    }
                    KeyCode::Esc => {
                        disable_raw_mode().ok();
                        return None;
                    }
                    _ => {}
                }

                // Drain any remaining key events in the buffer to prevent double moves
                while event::poll(Duration::from_millis(0)).unwrap_or(false) {
                    let _ = event::read();
                }
            }
        }
    }

}

/// Prompt for max runtime in seconds (0 = no limit)
fn prompt_runtime() -> Option<Duration> {
    println!("Enter max runtime in seconds (0 = no limit): ");
    let mut s = String::new();
    stdin().read_line(&mut s).ok()?;
    match s.trim().parse::<u64>() {
        Ok(0) => None,
        Ok(secs) => Some(Duration::from_secs(secs)),
        Err(_) => None,
    }
}
