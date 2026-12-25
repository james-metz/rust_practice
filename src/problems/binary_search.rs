//! # Binary Search
//!
//! `haystack` is sorted in ascending order. Find `target` in it.
//!
//! **Every time you look at an element, push its index onto `probes`.**
//! The visualizer animates your probes, and the tests check that you use
//! at most `floor(log2(n)) + 1` probes, so a linear scan won't pass.
//!
//! * Return `Some(index)` of a matching element (any one, if there are duplicates).
//! * Return `None` if the target isn't there (including for an empty slice).

pub fn binary_search(haystack: &[i32], target: i32, probes: &mut Vec<usize>) -> Option<usize> {
    todo!()
}

/// Bonus: return the index of the first element that is `>= target`
/// (i.e. where `target` would be inserted to keep the slice sorted).
/// Returns `haystack.len()` if every element is smaller.
///
/// `lower_bound(&[1, 3, 3, 5], 3) == 1`, `lower_bound(&[1, 3, 3, 5], 4) == 3`
pub fn lower_bound(haystack: &[i32], target: i32) -> usize {
    todo!()
}
