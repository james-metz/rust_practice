//! # N-Queens (Eight Queens, generalized)
//!
//! Place `n` queens on an `n x n` board so that no two attack each other
//! (no shared row, column or diagonal).
//!
//! Represent a placement as `queens: Vec<usize>`, where `queens[row] = col`.
//! Since there is one queen per row, rows can never clash.

/// Could a queen go in row `queens.len()` (the next empty row) at column
/// `col`, without being attacked by any queen already in `queens`?
pub fn is_safe(queens: &[usize], col: usize) -> bool {
    todo!()
}

/// Find any solution for an `n x n` board, or `None` if there isn't one.
///
/// **For the visualizer:** each time you place or remove a queen, push a
/// copy of your current partial placement onto `trace`
/// (`trace.push(queens.clone())`). The arcade animates your backtracking
/// from these snapshots.
pub fn solve_n_queens(n: usize, trace: &mut Vec<Vec<usize>>) -> Option<Vec<usize>> {
    todo!()
}

/// How many distinct solutions are there for an `n x n` board?
/// (8 -> 92)
pub fn count_n_queens(n: usize) -> usize {
    todo!()
}
