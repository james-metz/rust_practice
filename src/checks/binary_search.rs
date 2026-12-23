use super::CheckResult;
use crate::problems::binary_search::{binary_search, lower_bound};

fn search(h: &[i32], t: i32) -> (Option<usize>, Vec<usize>) {
    let mut probes = Vec::new();
    let r = binary_search(h, t, &mut probes);
    (r, probes)
}

/// floor(log2(n)) + 1
fn budget(n: usize) -> usize {
    (usize::BITS - n.leading_zeros()) as usize
}

fn odds() -> Vec<i32> {
    (0..20).map(|i| i * 2 + 1).collect()
}

fn finds_every_element() -> CheckResult {
    let h = odds();
    for (i, &v) in h.iter().enumerate() {
        ensure_eq!(search(&h, v).0, Some(i), "binary_search({h:?}, {v})");
    }
    Ok(())
}

fn missing_values_return_none() -> CheckResult {
    let h = odds();
    for t in [-5, 0, 2, 20, 40, 100] {
        ensure_eq!(search(&h, t).0, None, "binary_search({h:?}, {t})");
    }
    Ok(())
}

fn tiny_inputs() -> CheckResult {
    ensure_eq!(search(&[], 5).0, None, "binary_search(&[], 5)");
    ensure_eq!(search(&[7], 7).0, Some(0), "binary_search(&[7], 7)");
    ensure_eq!(search(&[7], 3).0, None, "binary_search(&[7], 3)");
    ensure_eq!(search(&[7], 9).0, None, "binary_search(&[7], 9)");
    ensure_eq!(search(&[3, 8], 3).0, Some(0), "binary_search(&[3, 8], 3)");
    ensure_eq!(search(&[3, 8], 8).0, Some(1), "binary_search(&[3, 8], 8)");
    Ok(())
}

fn duplicates_are_fine() -> CheckResult {
    let h = [1, 2, 2, 2, 2, 3, 9];
    let r = search(&h, 2).0;
    ensure!(matches!(r, Some(i) if h.get(i) == Some(&2)), "binary_search({h:?}, 2) should point at any of the 2s, got {r:?}");
    Ok(())
}

fn probes_stay_logarithmic() -> CheckResult {
    let h: Vec<i32> = (0..1000).map(|i| i * 3).collect();
    let max = budget(h.len());
    for t in [0, 3, 1500, 2331, 2997, 2998, -1, 5000] {
        let (_, p) = search(&h, t);
        ensure!(!p.is_empty(), "no probes recorded: push every index you look at onto `probes`");
        ensure!(p.iter().all(|&i| i < h.len()), "probe index out of bounds: {p:?}");
        ensure!(
            p.len() <= max,
            "searching for {t} took {} probes; on 1000 items binary search needs at most {max}\n  probes: {p:?}",
            p.len()
        );
    }
    Ok(())
}

fn million_elements() -> CheckResult {
    let h: Vec<i32> = (0..1_000_000).collect();
    for t in [0, 765_432, 999_999, 1_000_000, -1] {
        let (r, p) = search(&h, t);
        let expected = (0..1_000_000).contains(&t).then_some(t as usize);
        ensure_eq!(r, expected, "binary_search(0..1_000_000, {t})");
        ensure!(p.len() <= 20, "took {} probes for {t}; should be at most 20", p.len());
    }
    Ok(())
}

fn lower_bound_insertion_point() -> CheckResult {
    let h = [1, 3, 3, 5];
    for (t, want) in [(0, 0), (1, 0), (2, 1), (3, 1), (4, 3), (5, 3), (6, 4)] {
        ensure_eq!(lower_bound(&h, t), want, "lower_bound({h:?}, {t})");
    }
    ensure_eq!(lower_bound(&[], 3), 0, "lower_bound(&[], 3)");
    Ok(())
}

register!(
    finds_every_element,
    missing_values_return_none,
    tiny_inputs,
    duplicates_are_fine,
    probes_stay_logarithmic,
    million_elements,
    lower_bound_insertion_point,
);
