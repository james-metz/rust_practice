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
    todo!()
}

/// Compute the next generation. Return a new grid with the same dimensions.
/// Don't update cells in place while you're still reading the old grid.
pub fn next_generation(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    todo!()
}
