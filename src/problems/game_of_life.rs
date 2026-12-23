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
    if grid.len() < 1 {
        return 0;
    }
    let col_size: i64 = grid[0]
        .len()
        .try_into()
        .expect("usize value exceeded i64::MAX");

    for j in options {
        if row <= 0 && j < 0 {
            continue;
        }
        for k in options {
            if col <= 0 && k < 0 {
                continue;
            }

            let check_row: i64 = row.try_into().expect("usize value exceeded i64::MAX") + j;
            let check_col: i64 = col.try_into().expect("usize value exceeded i64::MAX") + k;

            if check_row > 0 && check_row < row_size && check_col > 0 && check_col < col_size {
                // need to cast to usize
                if grid[usize::try_from(check_row).expect("Number cannot be negative")]
                    [usize::try_from(check_col).expect("Number cannot be negative")]
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Compute the next generation. Return a new grid with the same dimensions.
/// Don't update cells in place while you're still reading the old grid.
pub fn next_generation(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    todo!()
}
