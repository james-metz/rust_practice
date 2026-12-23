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
    todo!()
}

/// Grow a sorted prefix by inserting each new element where it belongs.
pub fn insertion_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    todo!()
}

/// Repeatedly find the smallest remaining element and swap it into place.
pub fn selection_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    todo!()
}

/// Pick a pivot, partition around it, recurse on both sides.
///
/// Tip: write a helper like
/// `fn quick_sort_range(arr: &mut [i32], lo: usize, hi: usize, frames: &mut Vec<Vec<i32>>)`
/// that works on indices of the whole array, so each frame captures the
/// whole array and not just a sub-slice.
pub fn quick_sort(arr: &mut [i32], frames: &mut Vec<Vec<i32>>) {
    todo!()
}
