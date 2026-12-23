use super::{oracle, CheckResult};
use crate::problems::sudoku::{is_valid_placement, solve_sudoku};

fn puzzle(i: usize) -> oracle::Board {
    oracle::parse_sudoku(oracle::PUZZLES[i].1)
}

fn spots_row_conflicts() -> CheckResult {
    let b = puzzle(0); // row 0: 5 3 . . 7 . . . .
    ensure!(!is_valid_placement(&b, 0, 2, 5), "5 at (0,2) clashes with the 5 at (0,0) in the same row");
    ensure!(!is_valid_placement(&b, 0, 8, 7), "7 at (0,8) clashes with the 7 at (0,4) in the same row");
    Ok(())
}

fn spots_column_conflicts() -> CheckResult {
    let b = puzzle(0); // column 0: 5 6 . 8 4 7 . . .
    ensure!(!is_valid_placement(&b, 2, 0, 4), "4 at (2,0) clashes with the 4 at (4,0) in the same column");
    ensure!(!is_valid_placement(&b, 8, 0, 5), "5 at (8,0) clashes with the 5 at (0,0) in the same column");
    Ok(())
}

fn spots_box_conflicts() -> CheckResult {
    let b = puzzle(0);
    ensure!(!is_valid_placement(&b, 1, 1, 8), "8 at (1,1) clashes with the 8 at (2,2) in the same 3x3 box");
    ensure!(!is_valid_placement(&b, 2, 0, 3), "3 at (2,0) clashes with the 3 at (0,1) in the same 3x3 box");
    Ok(())
}

fn allows_valid_digits() -> CheckResult {
    let b = puzzle(0);
    ensure!(is_valid_placement(&b, 0, 2, 4), "4 at (0,2) is fine");
    ensure!(is_valid_placement(&b, 4, 4, 5), "5 at (4,4) is fine");
    ensure!(is_valid_placement(&b, 0, 0, 5), "(0,0) already holds 5; checking 5 there should ignore the cell itself");
    Ok(())
}

fn solve(i: usize) -> CheckResult {
    let givens = puzzle(i);
    let mut b = givens;
    let ok = solve_sudoku(&mut b);
    ensure!(ok, "solve_sudoku returned false for the solvable puzzle {:?}", oracle::PUZZLES[i].0);
    oracle::sudoku_check(&b, &givens)
}

fn solves_classic() -> CheckResult {
    solve(0)
}

fn solves_euler() -> CheckResult {
    solve(1)
}

fn solves_hardest() -> CheckResult {
    solve(2)
}

fn reports_unsolvable() -> CheckResult {
    let mut b = puzzle(3);
    let before = b;
    ensure!(!solve_sudoku(&mut b), "this puzzle has no solution: (0,8) must be 9, but column 8 already has a 9");
    for r in 0..9 {
        for c in 0..9 {
            ensure!(before[r][c] == 0 || before[r][c] == b[r][c], "you changed a given at ({r},{c})");
        }
    }
    Ok(())
}

register!(
    spots_row_conflicts,
    spots_column_conflicts,
    spots_box_conflicts,
    allows_valid_digits,
    solves_classic,
    solves_euler,
    solves_hardest,
    reports_unsolvable,
);
