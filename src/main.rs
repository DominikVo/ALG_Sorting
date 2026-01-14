mod sorts;
mod progress;
mod run;
mod tui;

use crate::sorts::*;
use crate::run::{run_with_algorithms_num, run_with_algorithms_str};
use std::fs;
use std::time::Instant;

fn main() {
    match tui::choose_file_and_runtime() {
        None => {
            eprintln!("No file selected. Exiting.");
            return;
        }
        Some((path, max_runtime)) => {
            let selected_path = path;
            let content = match fs::read_to_string(&selected_path) {
                Ok(s) if !s.trim().is_empty() => s,
                _ => {
                    eprintln!("Failed to read `{}` or file empty", selected_path);
                    return;
                }
            };
            println!("Read file `{}`: {} bytes", selected_path, content.len());
            let start = Instant::now();
            let tokens: Vec<&str> = content.split_whitespace().collect();
            println!("Tokens found: {}", tokens.len());
            let all_int = !tokens.is_empty() && tokens.iter().all(|s| s.parse::<i32>().is_ok());
            println!("All tokens parse as i32: {}", all_int);

            if all_int {
                let num: Vec<i32> = tokens.iter().filter_map(|s| s.parse().ok()).collect();
                println!("Numeric items: {}", num.len());
                type SortFnI = fn(&mut [i32], crate::progress::Progress, usize, crate::progress::Cancel);
                let algorithms: Vec<(&str, SortFnI)> = vec![
                    ("Selection sort", selection_sort::<i32>),
                    ("Bubble sort", bubble_sort::<i32>),
                    ("Insertion sort", insertion_sort::<i32>),
                    ("Heap sort", heap_sort::<i32>),
                    ("Merge sort", merge_sort::<i32>),
                    ("Quick sort", quick_sort::<i32>),
                    ("Radix sort", radix_sort_i32),
                ];
                println!("Launching {} numeric algorithms", algorithms.len());
                run_with_algorithms_num(num, algorithms, start, max_runtime);
            } else {
                let words: Vec<String> = tokens.iter().map(|s| s.to_string()).collect();
                println!("String items: {}", words.len());
                type SortFnS = fn(&mut [String], crate::progress::Progress, usize, crate::progress::Cancel);
                let algorithms: Vec<(&str, SortFnS)> = vec![
                    ("Selection sort", selection_sort::<String>),
                    ("Bubble sort", bubble_sort::<String>),
                    ("Insertion sort", insertion_sort::<String>),
                    ("Heap sort", heap_sort::<String>),
                    ("Merge sort", merge_sort::<String>),
                    ("Quick sort", quick_sort::<String>),
                    ("Radix sort", radix_sort_string),
                ];
                println!("Launching {} string algorithms", algorithms.len());
                run_with_algorithms_str(words, algorithms, start, max_runtime);
            }
        }
    }
}
