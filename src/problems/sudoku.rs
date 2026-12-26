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
    // iterate through all cells
    let mut row_idx: usize = 0;
    for cells_in_row in board {
        let mut col_idx: usize = 0;
        for cell in cells_in_row {
            // cell shares row or column, but not both
            if (row_idx == row) ^ (col_idx == col) {
                if digit == *cell {
                    return false;
                }
            }
            // cell is in the same block (usize division truncates and does not round)
            if (row_idx / 3) == (row / 3) && (col_idx / 3) == (col / 3) {
                if digit == *cell && !(row_idx == row && col_idx == col) {
                    return false;
                }
            }
            col_idx += 1;
        }
        row_idx += 1;
    }
    return true;
}

/// Fill in every 0 so the board is solved. Return `true` if you solved it,
/// or `false` if the puzzle has no solution. Never change the given
/// (non-zero) cells.
pub fn solve_sudoku(board: &mut Board) -> bool {
    let mut min_cell_value: u8 = 1;
    let solved: bool;
    let mut placements: Vec<(usize, usize)> = vec![]; // all moves used to complete the grid. This is used for back tracking on deadends.

    let mut count = 0;
    loop {
        // check for runaway loop or win condition
        count += 1;
        if count > 1_000_000 {
            panic!("Loop continued for too long.")
        }
        let Some(cell_position) = find_empty_cell(board) else {
            solved = true;
            break;
        };

        // place the first number that works if possible
        let mut cell_placed = false;
        for guess in min_cell_value..=9 {
            let valid_guess = is_valid_placement(board, cell_position.0, cell_position.1, guess);
            if valid_guess {
                board[cell_position.0][cell_position.1] = guess;
                cell_placed = true;
                placements.push(cell_position);
                min_cell_value = 1;
                break;
            }
        }

        // if no valid placements, we are in a deadend, back track and increase the minimum guess value to skip the dead end.
        if !cell_placed {
            loop {
                let Some(prior) = placements.pop() else {
                    return false;
                };

                let cell_value = board[prior.0][prior.1];
                board[prior.0][prior.1] = 0 as u8;
                min_cell_value = cell_value + 1;

                if min_cell_value <= 9 {
                    break;
                }
                // repeat until valid min_cell_value is found or we run out of placements
            }
        }
    }

    return solved;
}

// returns (row, col) of the next empty (0) cell, and returns None when board is complete.
fn find_empty_cell(board: &Board) -> Option<(usize, usize)> {
    let mut row_idx = 0;
    for row in board {
        let mut col_idx = 0;
        for cell in row {
            if *cell == (0 as u8) {
                return Some((row_idx, col_idx));
            }
            col_idx += 1;
        }
        row_idx += 1;
    }
    return None;
}
