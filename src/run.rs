// rust
// File: src/run.rs
use crate::progress::{draw_tui, Progress, Cancel};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, Ordering};

pub fn run_with_algorithms_num(
    data: Vec<i32>,
    algorithms: Vec<(&str, fn(&mut [i32], Progress, usize, Cancel))>,
    start: Instant,
    max_runtime: Option<Duration>,
) {
    let progress: Progress = Arc::new(Mutex::new(
        algorithms.iter()
            .map(|(name, _)| (name.to_string(), 0.0, false, Duration::ZERO))
            .collect(),
    ));

    let results_bool: Arc<Mutex<Vec<Option<bool>>>> = Arc::new(Mutex::new(vec![None; algorithms.len()]));
    let results_data: Arc<Mutex<Vec<Option<Vec<i32>>>>> = Arc::new(Mutex::new(vec![None; algorithms.len()]));

    let cancel: Cancel = Arc::new(AtomicBool::new(false));

    // optional monitor thread to cancel after timeout
    if let Some(max) = max_runtime {
        let cancel_clone = cancel.clone();
        let progress_clone = progress.clone();
        let start_clone = start;
        thread::spawn(move || {
            thread::sleep(max);
            cancel_clone.store(true, Ordering::Relaxed);
            eprintln!("Max runtime {:?} reached. Cancelling remaining sorts.", max);
            // snapshot times for any currently running items
            let mut lock = progress_clone.lock().unwrap();
            for p in lock.iter_mut() {
                if !p.2 {
                    // mark as finished for loop termination, but DON'T force percentage to 1.0
                    p.2 = true;
                    p.3 = start_clone.elapsed();
                }
            }
        });
    }

    let mut handles = vec![];
    for (i, (_name, func)) in algorithms.into_iter().enumerate() {
        let mut data = data.clone();
        let progress_clone = Arc::clone(&progress);
        let results_bool_clone = Arc::clone(&results_bool);
        let results_data_clone = Arc::clone(&results_data);
        let cancel_clone = Arc::clone(&cancel);

        let handle = thread::spawn(move || {
            let t0 = Instant::now();
            func(&mut data, progress_clone.clone(), i, cancel_clone.clone());
            let elapsed = t0.elapsed();

            let ok = data.windows(2).all(|w| w[0] <= w[1]);

            {
                let mut res_lock = results_bool_clone.lock().unwrap();
                res_lock[i] = Some(ok);
            }
            {
                let mut data_lock = results_data_clone.lock().unwrap();
                data_lock[i] = Some(data);
            }

            // If the sort was cancelled, don't force percentage to 100\% or mark as "done" here.
            // The monitor already set times/done flags when cancelling to allow the loop to exit.
            if !cancel_clone.load(Ordering::Relaxed) {
                let mut lock = progress_clone.lock().unwrap();
                lock[i].1 = 1.0;
                lock[i].2 = true;
                lock[i].3 = elapsed;
            } else {
                let mut lock = progress_clone.lock().unwrap();
                lock[i].3 = elapsed;
            }
        });
        handles.push(handle);
    }

    tui_loop_and_join(progress.clone(), results_bool.clone(), handles, start, max_runtime);

    // ------------------ write sorted outputs with header info ------------------
    let out_dir = "sorted_outputs";
    let _ = fs::create_dir_all(out_dir);
    let lock = progress.lock().unwrap();
    let data_lock = results_data.lock().unwrap();

    for (i, (name, _, done, time)) in lock.iter().enumerate() {
        let safe_name: String = name.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let filename = format!("{}/{}_{}.txt", out_dir, safe_name, i);

        let pct = (lock[i].1 * 100.0).min(100.0);

        let content = match &data_lock[i] {
            Some(v) => {
                let mut lines = Vec::new();
                lines.push(format!("Algorithm: {}", name));
                lines.push(format!("Sorted successfully: {}", done));
                lines.push(format!("Elapsed time: {:?}", time));
                lines.push(format!("Percentage sorted: {:.2}%", pct));
                lines.push("----- Sorted Data -----".to_string());
                lines.extend(v.iter().map(|n| n.to_string()));
                lines.join("\n")
            },
            None => format!("Algorithm: {}\n(no data)", name),
        };

        if let Err(e) = fs::write(&filename, content) {
            eprintln!("failed to write {}: {}", filename, e);
        }

        println!(" - {}: sorted = {}  time = {:?}  {:.2}% complete", name, done, time, pct);
    }
}

// -------------------------- String version --------------------------

pub fn run_with_algorithms_str(
    data: Vec<String>,
    algorithms: Vec<(&str, fn(&mut [String], Progress, usize, Cancel))>,
    start: Instant,
    max_runtime: Option<Duration>,
) {
    let progress: Progress = Arc::new(Mutex::new(
        algorithms.iter()
            .map(|(name, _)| (name.to_string(), 0.0, false, Duration::ZERO))
            .collect(),
    ));

    let results_bool: Arc<Mutex<Vec<Option<bool>>>> = Arc::new(Mutex::new(vec![None; algorithms.len()]));
    let results_data: Arc<Mutex<Vec<Option<Vec<String>>>>> = Arc::new(Mutex::new(vec![None; algorithms.len()]));
    let cancel: Cancel = Arc::new(AtomicBool::new(false));

    if let Some(max) = max_runtime {
        let cancel_clone = cancel.clone();
        let progress_clone = progress.clone();
        let start_clone = start;
        thread::spawn(move || {
            thread::sleep(max);
            cancel_clone.store(true, Ordering::Relaxed);
            eprintln!("Max runtime {:?} reached. Cancelling remaining sorts.", max);
            let mut lock = progress_clone.lock().unwrap();
            for p in lock.iter_mut() {
                if !p.2 {
                    // mark as finished for loop termination, but keep reported percentage intact
                    p.2 = true;
                    p.3 = start_clone.elapsed();
                }
            }
        });
    }

    let mut handles = vec![];
    for (i, (_name, func)) in algorithms.into_iter().enumerate() {
        let mut data = data.clone();
        let progress_clone = Arc::clone(&progress);
        let results_bool_clone = Arc::clone(&results_bool);
        let results_data_clone = Arc::clone(&results_data);
        let cancel_clone = Arc::clone(&cancel);

        let handle = thread::spawn(move || {
            let t0 = Instant::now();
            func(&mut data, progress_clone.clone(), i, cancel_clone.clone());
            let elapsed = t0.elapsed();

            let ok = data.windows(2).all(|w| w[0] <= w[1]);

            {
                let mut res_lock = results_bool_clone.lock().unwrap();
                res_lock[i] = Some(ok);
            }
            {
                let mut data_lock = results_data_clone.lock().unwrap();
                data_lock[i] = Some(data);
            }

            if !cancel_clone.load(Ordering::Relaxed) {
                let mut lock = progress_clone.lock().unwrap();
                lock[i].1 = 1.0;
                lock[i].2 = true;
                lock[i].3 = elapsed;
            } else {
                let mut lock = progress_clone.lock().unwrap();
                lock[i].3 = elapsed;
            }
        });
        handles.push(handle);
    }

    tui_loop_and_join(progress.clone(), results_bool.clone(), handles, start, max_runtime);

    // write sorted outputs with header info
    let out_dir = "sorted_outputs";
    let _ = fs::create_dir_all(out_dir);
    let lock = progress.lock().unwrap();
    let data_lock = results_data.lock().unwrap();

    for (i, (name, _, done, time)) in lock.iter().enumerate() {
        let safe_name: String = name.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let filename = format!("{}/{}_{}.txt", out_dir, safe_name, i);

        let pct = (lock[i].1 * 100.0).min(100.0);

        let content = match &data_lock[i] {
            Some(v) => {
                let mut lines = Vec::new();
                lines.push(format!("Algorithm: {}", name));
                lines.push(format!("Elapsed time: {:?}", time));
                lines.push(format!("Percentage sorted: {:.2}%", pct));
                lines.push("----- Sorted Data -----".to_string());
                lines.extend(v.iter().map(|s| s.to_string()));
                lines.join("\n")
            },
            None => format!("Algorithm: {}\n(no data)", name),
        };

        if let Err(e) = fs::write(&filename, content) {
            eprintln!("failed to write {}: {}", filename, e);
        }

        println!(" - {}: sorted = {}  time = {:?}  {:.2}% complete", name, done, time, pct);
    }
}

pub fn tui_loop_and_join(
    progress: Progress,
    results: Arc<Mutex<Vec<Option<bool>>>>,
    handles: Vec<std::thread::JoinHandle<()>>,
    start: Instant,
    max_runtime: Option<Duration>,
) {
    let mut handles = handles;
    loop {
        let all_done = {
            let lock = progress.lock().unwrap();
            lock.iter().all(|(_, _, done, _)| *done)
        };
        draw_tui(&progress, start, max_runtime);
        if all_done {
            break;
        }
        thread::sleep(Duration::from_millis(150));
    }

    for h in handles {
        match h.join() {
            Ok(_) => {}
            Err(e) => {
                if let Some(s) = e.downcast_ref::<&str>() {
                    eprintln!("Worker thread panicked: {}", s);
                } else if let Some(s) = e.downcast_ref::<String>() {
                    eprintln!("Worker thread panicked: {}", s);
                } else {
                    eprintln!("Worker thread panicked: (non-string payload) {:?}", e);
                }
            }
        }
    }

    println!("\nAll sorting algorithms finished in {:?}", start.elapsed());
    let lock = progress.lock().unwrap();
    let res_lock = results.lock().unwrap();
    for (i, (name, _, _, time)) in lock.iter().enumerate() {
        let pct = (lock[i].1 * 100.0).min(100.0);
        let ok = res_lock.get(i).and_then(|o| *o).unwrap_or(false);
        println!(" - {}: sorted = {}  time = {:?}  {:.2}% complete", name, ok, time, pct);
    }
}
