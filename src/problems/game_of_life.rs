//! # Conway's Game of Life (bonus)
//!
//! `grid[row][col]` is `true` for a live cell. Cells outside the grid
//! count as dead (no wrap-around).
//!
//! Each generation:
//! * a live cell with 2 or 3 live neighbours survives
//! * a dead cell with exactly 3 live neighbours comes alive
//! * every other cell is dead in the next generation
//!
//! Neighbours are the 8 surrounding cells (including diagonals).

/// Count the live neighbours of `(row, col)`. Don't count the cell itself!
pub fn count_neighbors(grid: &[Vec<bool>], row: usize, col: usize) -> usize {
    let mut count = 0;
    let options: [i64; 3] = [-1, 0, 1];
    let row_size: i64 = grid
        .len()
        .try_into()
        .expect("usize value exceeded i64::MAX");

    // col size check will fail if grid_len is not atleast 1
    if grid.len() < 1 {
        return 0;
    }
    let col_size: i64 = grid[0]
        .len()
        .try_into()
        .expect("usize value exceeded i64::MAX");

    for j in options {
        // check row value is valid
        let check_row = j + i64::try_from(row).expect("usize value exceeded i64::MAX");
        if check_row < 0 || check_row >= row_size {
            continue;
        }

        for k in options {
            // check col value is valid
            let check_col = k + i64::try_from(col).expect("usize value exceeded i64::MAX");
            if check_col < 0 || check_col >= col_size {
                continue;
            }

            if j == 0 && k == 0 {
                continue; // don't count the source cell
            }

            // check if cell is live
            if grid[usize::try_from(check_row).expect("Number cannot be negative")]
                [usize::try_from(check_col).expect("Number cannot be negative")]
            {
                count += 1;
            }
        }
    }
    count
}

/// Compute the next generation. Return a new grid with the same dimensions.
/// Don't update cells in place while you're still reading the old grid.
pub fn next_generation(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    // only update the cell based on og board state, do not check state against partially updated board
    let mut new_board: Vec<Vec<bool>> = vec![];

    let empty_vec: Vec<bool> = vec![];

    let mut r_idx = 0;
    for row in grid {
        let mut c_idx = 0;
        let mut new_row: Vec<bool> = vec![];
        for cell in row {
            let live_neighbors = count_neighbors(grid, r_idx, c_idx);
            let new_value = decide_fate(cell, live_neighbors);
            new_row.push(new_value);
            c_idx += 1;
        }
        new_board.push(new_row);
        r_idx += 1;
    }
    return new_board;
}

fn decide_fate(alive: &bool, count: usize) -> bool {
    if *alive {
        // * a live cell with 2 or 3 live neighbours survives
        if count >= 2 && count <= 3 {
            return true;
        }
    } else {
        // * a dead cell with exactly 3 live neighbours comes alive
        if count == 3 {
            return true;
        }
    }
    // * every other cell is dead in the next generation
    return false;
}
