//! # Sorting Algorithms (bonus)
//!
//! Sort `arr` in place, ascending. Don't use `slice::sort`!
//!
//! **For the visualizer:** after every swap or write into the array, push a
//! snapshot of the WHOLE array: `frames.push(arr.to_vec())`. The arcade
//! replays these as an animated bar chart, and the number of frames is
//! your "step count" in the race between algorithms.

/// Repeatedly swap adjacent out-of-order pairs.
pub fn bubble_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    loop {
        let mut cursor = 0;
        let mut change_made = false;
        loop {
            if cursor >= (arr.len() - 1) {
                // finished sorting ( the last element is already bubbled up.)
                break;
            }

            if arr[cursor] > arr[cursor + 1] {
                change_made = true;
                let bigger = arr[cursor].clone();
                arr[cursor] = arr[cursor + 1].clone();
                arr[cursor + 1] = bigger.clone();
                frames.push(arr.to_vec());
            }
            cursor += 1;
        }
        if !change_made {
            break;
        }
    }
}

/// Grow a sorted prefix by inserting each new element where it belongs.
pub fn insertion_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    let mut prefix_size = 1;

    loop {
        if prefix_size >= arr.len() {
            break; // already sorted.
        }
        for i in (0..=prefix_size).rev() {
            if i == 0 {
                break;
            }
            if arr[i] < arr[i - 1] {
                let bigger = arr[i - 1].clone();
                arr[i - 1] = arr[i].clone();
                arr[i] = bigger.clone();
                frames.push(arr.to_vec());
            } else {
                // no need to sort this one anymore
                break;
            }
        }
        prefix_size += 1;
    }
}

/// Repeatedly find the smallest remaining element and swap it into place.
pub fn selection_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    let mut cursor = 0;

    loop {
        // if cursor has not made it to the last element yet
        if cursor == arr.len() {
            break;
        }
        // find smallest if possible
        let Some(smallest) = find_smallest(arr, cursor) else {
            panic!(
                "Smallest element could not be found, check for bounds issues in confirmed_smallest"
            );
        };

        // swap the smallest value to our cursor slot and move the cursor forward
        let buf = arr[cursor].clone();
        arr[cursor] = arr[smallest].clone();
        arr[smallest] = buf;
        cursor += 1;
        frames.push(arr.to_vec());
    }
}

///Finds smallest element and returns it's index
fn find_smallest(arr: &[i32], starting_idx: usize) -> Option<usize> {
    if starting_idx >= arr.len() {
        return None;
    }

    let mut smallest_value = 0;
    let mut smallest_idx = arr.len();

    let mut idx = 0;
    for i in arr {
        if idx < starting_idx {
            idx += 1;
            continue;
        }
        if smallest_idx == arr.len() {
            smallest_idx = idx;
            smallest_value = *i;
        } else {
            if smallest_value > *i {
                smallest_idx = idx;
                smallest_value = *i;
            }
        }
        idx += 1;
    }
    return Some(smallest_idx);
}

/// Pick a pivot, partition around it, recurse on both sides.
///
/// Tip: write a helper like
/// `fn quick_sort_range(arr: &mut [i32], lo: usize, hi: usize, frames: &mut Vec<Vec<i32>>)`
/// that works on indices of the whole array, so each frame captures the
/// whole array and not just a sub-slice.
pub fn quick_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {

    let avg_



}


fn quick_sort_range(arr: &mut[i32], lo:usize, hi:usize, frames:&mut Vec<Vec<i32>>) {




}

fn find_median(arr: &[i32]) -> i32 {



}
