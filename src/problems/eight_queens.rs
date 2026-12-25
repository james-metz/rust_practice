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
    if queens.len() == 0 {
        return true;
    }

    // the data structure already removes the possibility for matching row queens.
    // we only need to check for column and diagnonal threats

    // check for queens in the same column
    for existing_q_col in queens {
        if col == *existing_q_col {
            return false;
        }
    }

    // check for diaganol queens
    for row in 0..queens.len() {
        let offset = queens.len() - row;

        let col_existing_queen = queens[row];
        if col_existing_queen + offset == col {
            return false; // left diagonal
        }
        if col + offset == col_existing_queen {
            return false; // right diagonal
        }
    }

    return true;
}

/// Find any solution for an `n x n` board, or `None` if there isn't one.
///
/// **For the visualizer:** each time you place or remove a queen, push a
/// copy of your current partial placement onto `trace`
/// (`trace.push(queens.clone())`). The arcade animates your backtracking
/// from these snapshots.
pub fn solve_n_queens(n: usize, trace: &mut Vec<Vec<usize>>) -> Option<Vec<usize>> {
    let mut queens: Vec<usize> = vec![];

    let mut col_start = 0; // this will be adjusted as needed to ensure dead ends are avoided.
    let mut loop_count = 0;
    loop {
        loop_count += 1;
        if loop_count > 1_000_000_000 {
            break;
        }

        let mut col_found = false;
        for col in col_start..n {
            let queen_would_be_safe = is_safe(&queens, col);
            if queen_would_be_safe {
                queens.push(col);
                trace.push(queens.clone());
                col_found = true;
                col_start = 0;
                break;
            }
        }

        if !col_found {
            // if no safe columns are found, we have boxed ourselves into a corner.
            // Roll back one step and remove the option to choose the same dead end
            // on the next iteration with col_start adjustments.
            if queens.len() == 0 {
                // an invalid board will produce this outcome
                return None;
            }
            col_start = queens
                .last()
                .expect("no elements in queens, and col not found.")
                + 1;
            queens.pop();
            trace.push(queens.clone());
        }

        if queens.len() >= n {
            return Some(queens);
        }
    }

    return None;
}

/// How many distinct solutions are there for an `n x n` board?
/// (8 -> 92)
pub fn count_n_queens(n: usize) -> usize {
    let mut total_solutions = 0;
    // current solution
    let mut queens: Vec<usize> = vec![];

    let mut col_start = 0; // this will be adjusted as needed to ensure dead ends are avoided.
    let mut loop_count = 0;
    loop {
        loop_count += 1;
        if loop_count > 1_000_000_000 {
            break;
        }

        let mut col_found = false;
        for col in col_start..n {
            let queen_would_be_safe = is_safe(&queens, col);
            if queen_would_be_safe {
                queens.push(col);
                col_found = true;
                col_start = 0;
                break;
            }
        }

        if !col_found {
            // if no safe columns are found, we have boxed ourselves into a corner.
            // Roll back one step and remove the option to choose the same dead end
            // on the next iteration with col_start adjustments.
            if queens.len() == 0 {
                // all solutions are found.
                return total_solutions;
            }
            col_start = queens
                .last()
                .expect("no elements in queens, and col not found.")
                + 1;
            queens.pop();
        }

        if queens.len() >= n {
            // solution found, push to totals, and act as if this was a failure to use the standard back track path
            col_start = queens
                .last()
                .expect("no elements in queens, and col not found.")
                + 1;
            queens.pop();
            total_solutions += 1;
        }
    }

    // this should never happen, response should be returned from hot loop
    panic!("Loop limit exhausted before all options were evaluated, or an infinite loop was hit.")
}
