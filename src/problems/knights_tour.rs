//! # Knight's Tour
//!
//! Move a chess knight around an `n x n` board so that it lands on every
//! square exactly once. Positions are `(row, col)`, zero-based.
//!
//! The 8x8 test has a time limit, so plain brute force may be too slow.

/// All squares a knight at `pos` could jump to without leaving the board.
/// (Order doesn't matter.)
pub fn knight_moves(n: usize, pos: (usize, usize)) -> Vec<(usize, usize)> {
    todo!()
}

/// Find a tour that starts at `start` and visits all `n * n` squares.
/// Return the squares in order (the first one is `start`), or `None` if no
/// tour exists from there (for example on 3x3 or 4x4 boards).
pub fn knights_tour(n: usize, start: (usize, usize)) -> Option<Vec<(usize, usize)>> {
    todo!()
}
