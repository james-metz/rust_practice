use super::CheckResult;
use crate::problems::sorting::{bubble_sort, insertion_sort, quick_sort, selection_sort};

type SortFn = fn(&mut [i32], &mut Vec<Vec<i32>>);

fn cases() -> Vec<Vec<i32>> {
    vec![
        vec![],
        vec![1],
        vec![2, 1],
        vec![1, 2, 3, 4, 5],
        vec![5, 4, 3, 2, 1],
        vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5],
        vec![-3, 10, 0, -7, 7, 0, 2],
        vec![4, 4, 4, 4],
        (0..200).map(|i| (i * 7919 % 211) - 100).collect(),
    ]
}

fn sorts(name: &str, f: SortFn) -> CheckResult {
    for input in cases() {
        let mut v = input.clone();
        let mut frames = Vec::new();
        f(&mut v, &mut frames);
        let mut want = input.clone();
        want.sort();
        ensure_eq!(v, want, "{name}({input:?})");
    }
    Ok(())
}

fn records_frames(name: &str, f: SortFn) -> CheckResult {
    for input in [vec![5, 4, 3, 2, 1], vec![3, 1, 4, 1, 5, 9, 2, 6]] {
        let mut v = input.clone();
        let mut frames = Vec::new();
        f(&mut v, &mut frames);
        ensure!(
            !frames.is_empty(),
            "{name} recorded no frames: push `arr.to_vec()` after every swap/write"
        );
        let mut sorted = input.clone();
        sorted.sort();
        for (i, frame) in frames.iter().enumerate() {
            let mut s = frame.clone();
            s.sort();
            ensure!(
                s == sorted,
                "frame #{i} {frame:?} isn't a rearrangement of the input {input:?}; push the WHOLE array, not a slice"
            );
        }
        ensure_eq!(frames.last().unwrap(), &sorted, "{name}: the final frame should be the sorted array");
    }
    Ok(())
}

fn bubble_sort_sorts() -> CheckResult {
    sorts("bubble_sort", bubble_sort)
}
fn bubble_sort_frames() -> CheckResult {
    records_frames("bubble_sort", bubble_sort)
}
fn insertion_sort_sorts() -> CheckResult {
    sorts("insertion_sort", insertion_sort)
}
fn insertion_sort_frames() -> CheckResult {
    records_frames("insertion_sort", insertion_sort)
}
fn selection_sort_sorts() -> CheckResult {
    sorts("selection_sort", selection_sort)
}
fn selection_sort_frames() -> CheckResult {
    records_frames("selection_sort", selection_sort)
}
fn quick_sort_sorts() -> CheckResult {
    sorts("quick_sort", quick_sort)
}
fn quick_sort_frames() -> CheckResult {
    records_frames("quick_sort", quick_sort)
}

register!(
    bubble_sort_sorts,
    bubble_sort_frames,
    insertion_sort_sorts,
    insertion_sort_frames,
    selection_sort_sorts,
    selection_sort_frames,
    quick_sort_sorts,
    quick_sort_frames,
);
