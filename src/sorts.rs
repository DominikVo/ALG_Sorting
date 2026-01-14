use crate::progress::{Progress, Cancel};
use std::sync::atomic::Ordering;

// ------------------------ Generic sorts ------------------------

pub fn selection_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n == 0 { return; }

    for i in 0..n {
        if cancel.load(Ordering::Relaxed) { break; }
        let mut min_i = i;
        for j in (i + 1)..n {
            if cancel.load(Ordering::Relaxed) { break; }
            if arr[j] < arr[min_i] { min_i = j; }
        }
        arr.swap(i, min_i);

        let mut p = progress.lock().unwrap();
        p[index].1 = (i + 1) as f32 / n as f32;
    }
}

pub fn bubble_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n <= 1 { return; }

    let mut swapped = true;
    let mut pass = 0;
    while swapped {
        if cancel.load(Ordering::Relaxed) { break; }
        swapped = false;
        for i in 0..(n - 1 - pass) {
            if cancel.load(Ordering::Relaxed) { break; }
            if arr[i] > arr[i + 1] {
                arr.swap(i, i + 1);
                swapped = true;
            }
        }
        pass += 1;
        let mut p = progress.lock().unwrap();
        p[index].1 = pass as f32 / (n - 1) as f32;
    }
}

pub fn insertion_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n <= 1 { return; }

    for i in 1..n {
        if cancel.load(Ordering::Relaxed) { break; }
        let key = arr[i].clone();
        let mut j = i;
        while j > 0 && arr[j - 1] > key {
            if cancel.load(Ordering::Relaxed) { break; }
            arr[j] = arr[j - 1].clone();
            j -= 1;
        }
        arr[j] = key;

        let mut p = progress.lock().unwrap();
        p[index].1 = i as f32 / (n - 1) as f32;
    }
}

// ------------------------ Heap Sort ------------------------

fn heapify<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], n: usize, i: usize, cancel: &Cancel
) {
    if cancel.load(Ordering::Relaxed) { return; }

    let mut largest = i;
    let l = 2 * i + 1;
    let r = 2 * i + 2;

    if l < n && arr[l] > arr[largest] { largest = l; }
    if r < n && arr[r] > arr[largest] { largest = r; }

    if largest != i {
        arr.swap(i, largest);
        heapify(arr, n, largest, cancel);
    }
}

pub fn heap_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n == 0 { return; }

    for i in (0..n/2).rev() {
        if cancel.load(Ordering::Relaxed) { return; }
        heapify(arr, n, i, &cancel);
    }

    for i in (1..n).rev() {
        if cancel.load(Ordering::Relaxed) { break; }
        arr.swap(0, i);
        heapify(arr, i, 0, &cancel);

        let mut p = progress.lock().unwrap();
        p[index].1 = (n - i) as f32 / n as f32;
    }
}

// ------------------------ Merge Sort ------------------------

fn merge<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], l: usize, m: usize, r: usize, cancel: &Cancel
) {
    if cancel.load(Ordering::Relaxed) { return; }

    let mut left = arr[l..=m].to_vec();
    let mut right = arr[m+1..=r].to_vec();
    let mut i = 0;
    let mut j = 0;
    let mut k = l;

    while i < left.len() && j < right.len() {
        if cancel.load(Ordering::Relaxed) { return; }
        if left[i] <= right[j] {
            arr[k] = left[i].clone();
            i += 1;
        } else {
            arr[k] = right[j].clone();
            j += 1;
        }
        k += 1;
    }

    while i < left.len() {
        if cancel.load(Ordering::Relaxed) { return; }
        arr[k] = left[i].clone();
        i += 1; k += 1;
    }

    while j < right.len() {
        if cancel.load(Ordering::Relaxed) { return; }
        arr[k] = right[j].clone();
        j += 1; k += 1;
    }
}

pub fn merge_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n <= 1 { return; }

    let total_passes = (n as f32).log2().ceil() as u32;
    let mut pass_num = 0;
    let mut curr_size = 1;

    while curr_size < n {
        if cancel.load(Ordering::Relaxed) { break; }
        let mut left_start = 0;

        while left_start < n - 1 {
            if cancel.load(Ordering::Relaxed) { break; }
            let mid = (left_start + curr_size - 1).min(n - 1);
            let right_end = (left_start + 2*curr_size - 1).min(n - 1);
            if mid < right_end { merge(arr, left_start, mid, right_end, &cancel); }
            left_start += 2 * curr_size;
        }

        curr_size *= 2;
        pass_num += 1;
        let mut p = progress.lock().unwrap();
        p[index].1 = pass_num as f32 / total_passes as f32;
    }
}

// ------------------------ Quick Sort (iterative) ------------------------

fn partition<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], low: isize, high: isize, cancel: &Cancel
) -> isize {
    if cancel.load(Ordering::Relaxed) { return low; }

    let pivot = arr[high as usize].clone();
    let mut i = low - 1;

    for j in low..high {
        if cancel.load(Ordering::Relaxed) { break; }
        if arr[j as usize] < pivot {
            i += 1;
            arr.swap(i as usize, j as usize);
        }
    }
    arr.swap((i+1) as usize, high as usize);
    i + 1
}

pub fn quick_sort<T: Ord + Clone + Send + 'static>(
    arr: &mut [T], progress: Progress, index: usize, cancel: Cancel
) {
    let n = arr.len();
    if n == 0 { return; }

    let mut stack: Vec<(isize,isize)> = vec![(0,(n-1) as isize)];
    let mut processed_intervals = 0usize;

    while let Some((low, high)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) { break; }
        if low < high {
            let pi = partition(arr, low, high, &cancel);
            processed_intervals += 1;

            {
                let mut p = progress.lock().unwrap();
                p[index].1 = (processed_intervals as f32 / n as f32).min(1.0);
            }

            let left_valid = pi - 1 >= low;
            let right_valid = pi + 1 <= high;
            let left_size = if left_valid { (pi-1 - low) as usize } else {0};
            let right_size = if right_valid { (high - (pi+1)) as usize } else {0};

            if left_valid && right_valid {
                if left_size > right_size {
                    stack.push((low, pi-1));
                    stack.push((pi+1, high));
                } else {
                    stack.push((pi+1, high));
                    stack.push((low, pi-1));
                }
            } else if left_valid {
                stack.push((low, pi-1));
            } else if right_valid {
                stack.push((pi+1, high));
            }
        } else if low == high {
            processed_intervals += 1;
            let mut p = progress.lock().unwrap();
            p[index].1 = (processed_intervals as f32 / n as f32).min(1.0);
        }
    }

    if !cancel.load(Ordering::Relaxed) {
        let mut p = progress.lock().unwrap();
        p[index].1 = 1.0;
        p[index].2 = true;
    }
}

// ------------------------ Radix Sort i32 (supports negatives) ------------------------

fn counting_sort_radix(arr: &mut [i32], exp: i64, cancel: &Cancel) {
    if cancel.load(Ordering::Relaxed) { return; }

    let mut output = vec![0i32; arr.len()];
    let mut count = vec![0usize; 19]; // digits -9..9 => 0..18

    for &num_i in arr.iter() {
        if cancel.load(Ordering::Relaxed) { return; }
        let num = num_i as i64;
        let digit = ((num / exp) % 10 + 9) as usize;
        count[digit] += 1;
    }

    for i in 1..19 { count[i] += count[i - 1]; }

    for &num_i in arr.iter().rev() {
        if cancel.load(Ordering::Relaxed) { return; }
        let num = num_i as i64;
        let digit = ((num / exp) % 10 + 9) as usize;
        let pos = count[digit] - 1;
        output[pos] = num_i;
        count[digit] -= 1;
    }

    arr.copy_from_slice(&output);
}

pub fn radix_sort_i32(arr: &mut [i32], progress: Progress, index: usize, cancel: Cancel) {
    if arr.is_empty() { return; }

    // compute max absolute using i64 to avoid overflow for i32::MIN
    let max_abs_i64 = arr.iter().map(|&x| (x as i64).abs()).max().unwrap();
    if max_abs_i64 == 0 { return; }

    let num_passes = (max_abs_i64 as f64).log10().floor() as u32 + 1;
    let mut exp: i64 = 1;

    for i in 0..num_passes {
        if cancel.load(Ordering::Relaxed) { break; }
        counting_sort_radix(arr, exp, &cancel);
        exp *= 10;

        let mut p = progress.lock().unwrap();
        p[index].1 = (i + 1) as f32 / num_passes as f32;
    }
}


// ------------------------ Radix Sort String (UTF-8 safe) ------------------------

pub fn radix_sort_string(arr: &mut [String], progress: Progress, index: usize, cancel: Cancel) {
    let max_len = arr.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    if max_len == 0 { return; }

    for pos in (0..max_len).rev() {
        if cancel.load(Ordering::Relaxed) { break; }
        let mut buckets: std::collections::BTreeMap<u32, Vec<String>> = std::collections::BTreeMap::new();

        for s in arr.iter() {
            if cancel.load(Ordering::Relaxed) { break; }
            let key = s.chars().nth(pos).map(|c| c as u32).unwrap_or(0);
            buckets.entry(key).or_default().push(s.clone());
        }

        let mut idx = 0;
        for bucket in buckets.values() {
            for s in bucket {
                if cancel.load(Ordering::Relaxed) { break; }
                arr[idx] = s.clone();
                idx += 1;
            }
        }

        let mut p = progress.lock().unwrap();
        p[index].1 = (max_len - pos) as f32 / max_len as f32;
    }
}
