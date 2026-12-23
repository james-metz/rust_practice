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
    if haystack.len() == 0 {
        return None;
    }
    if haystack.len() == 1 {
        if haystack[0] == target {
            probes.push(0);
            return Some(0);
        } else {
            return None;
        }
    }

    // min and mac are inclusive limits to what a correct guess could be.
    let mut min = 0;
    let mut max = haystack.len() - 1;
    let mut count = 0;
    loop {
        // prevent infinite loops
        if count >= haystack.len() {
            break;
        }
        count += 1;

        // guess should be bisecting the remaining available options.
        let guess = generate_guess(min, max);
        probes.push(guess);

        // perfect guess
        if haystack[guess] == target {
            return Some(guess);
        }

        // adjust bounds
        if haystack[guess] > target {
            max = guess - 1;
        }
        if haystack[guess] < target {
            min = guess + 1;
        }
        if min == max {
            if haystack[max] == target {
                probes.push(max);
                return Some(max);
            } else {
                return None;
            }
        }
        if min > max {
            // value is not in Vec
            return None;
        }
    }
    return None;
}

fn generate_guess(min: usize, max: usize) -> usize {
    if min > max {
        panic!("Max must be greater than or less than min.")
    }
    if max - min > 1 {
        return ((max - min) / 2) + min;
    } else {
        return max;
    }
}

/// Bonus: return the index of the first element that is `>= target`
/// (i.e. where `target` would be inserted to keep the slice sorted).
/// Returns `haystack.len()` if every element is smaller.
///
/// `lower_bound(&[1, 3, 3, 5], 3) == 1`, `lower_bound(&[1, 3, 3, 5], 4) == 3`
pub fn lower_bound(haystack: &[i32], target: i32) -> usize {
    let mut latest_valid_response: usize = 0;
    let mut counter: usize = 0;
    for val in haystack {
        counter += 1;

        if *val < target {
            latest_valid_response = counter;
        }
    }
    return latest_valid_response;
    /*
    // binary search for an element such that we can skip redundant checks
    let mut probes = Vec::new();
    let index_of_taget =
        binary_search(haystack, target, &mut probes).unwrap_or_else(|| haystack.len());

    // find lower bound linear search
    let mut lower = index_of_taget;
    loop {
        if (lower - 1) >= 0 && haystack[lower - 1] >= target {
            lower -= 1;
        } else {
            break;
        }
    }

    return lower;
    */
}

/*
*
*
*  let mut probes = Vec::new();

let res = binary_search(haystack, target, &mut probes);

let match_idx = res.unwrap_or_else(|| haystack.len());
if match_idx == haystack.len() {
    return match_idx;
} else {
    let mut last_valid_idx = match_idx;
    loop {
        if last_valid_idx <= 0 {
            // no more indexes to check, lower bound is first slot.
            return last_valid_idx;
        } else {

            let next_idx = last_valid_idx - 1;


        }
    }
}
*/
