//! # Sudoku (bonus)
//!
//! A board is a 9x9 array of digits, with `0` for empty cells.
//! A solved board has every digit 1-9 exactly once in each row, each column
//! and each 3x3 box.

pub type Board = [[u8; 9]; 9];

/// Could `digit` go at `(row, col)` without clashing with another cell in
/// the same row, column or 3x3 box? Ignore whatever is currently at
/// `(row, col)` itself.
///
/// The arcade uses this to check your moves when you play by hand.
pub fn is_valid_placement(board: &Board, row: usize, col: usize, digit: u8) -> bool {
    todo!()
}

/// Fill in every 0 so the board is solved. Return `true` if you solved it,
/// or `false` if the puzzle has no solution. Never change the given
/// (non-zero) cells.
pub fn solve_sudoku(board: &mut Board) -> bool {
    todo!()
}
