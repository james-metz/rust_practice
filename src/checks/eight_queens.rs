use super::{oracle, CheckResult};
use crate::problems::eight_queens::{count_n_queens, is_safe, solve_n_queens};

fn solve(n: usize) -> Option<Vec<usize>> {
    let mut trace = Vec::new();
    solve_n_queens(n, &mut trace)
}

fn is_safe_columns() -> CheckResult {
    ensure!(is_safe(&[], 0), "is_safe(&[], 0): an empty board is always safe");
    ensure!(!is_safe(&[1], 1), "is_safe(&[1], 1) should be false: same column as the queen in row 0");
    ensure!(!is_safe(&[3, 0], 3), "is_safe(&[3, 0], 3) should be false: same column as row 0");
    Ok(())
}

fn is_safe_diagonals() -> CheckResult {
    ensure!(!is_safe(&[1], 0), "is_safe(&[1], 0) should be false: diagonal with (0,1)");
    ensure!(!is_safe(&[1], 2), "is_safe(&[1], 2) should be false: diagonal with (0,1)");
    ensure!(is_safe(&[1], 3), "is_safe(&[1], 3) should be true");
    ensure!(!is_safe(&[0, 2], 1), "is_safe(&[0, 2], 1) should be false: diagonal with (1,2)");
    ensure!(!is_safe(&[0, 3], 2), "is_safe(&[0, 3], 2) should be false: diagonal with (1,3)");
    ensure!(is_safe(&[0, 2], 4), "is_safe(&[0, 2], 4) should be true");
    Ok(())
}

fn solves_eight() -> CheckResult {
    match solve(8) {
        None => Err("solve_n_queens(8) returned None, but there are 92 solutions".into()),
        Some(q) => oracle::queens_check(8, &q),
    }
}

fn impossible_sizes() -> CheckResult {
    for n in [2, 3] {
        ensure_eq!(solve(n), None, "solve_n_queens({n}) has no solution");
    }
    Ok(())
}

fn many_sizes() -> CheckResult {
    for n in [1, 4, 5, 6, 7, 10, 12] {
        match solve(n) {
            Some(q) => oracle::queens_check(n, &q).map_err(|e| format!("n = {n}: {e}"))?,
            None => return Err(format!("solve_n_queens({n}) returned None, but a solution exists")),
        }
    }
    Ok(())
}

fn counts_solutions() -> CheckResult {
    for n in 1..=8 {
        ensure_eq!(count_n_queens(n), oracle::QUEENS_COUNTS[n], "count_n_queens({n})");
    }
    Ok(())
}

fn records_a_trace() -> CheckResult {
    let mut trace = Vec::new();
    solve_n_queens(6, &mut trace);
    ensure!(
        !trace.is_empty(),
        "trace is empty: push `queens.clone()` each time you place or remove a queen so the visualizer can animate it"
    );
    ensure!(trace.iter().all(|f| f.len() <= 6), "a trace frame has more than 6 queens");
    Ok(())
}

register!(is_safe_columns, is_safe_diagonals, solves_eight, impossible_sizes, many_sizes, counts_solutions, records_a_trace);
