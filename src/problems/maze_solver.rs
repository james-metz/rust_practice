//! # Maze Solver (bonus)
//!
//! The maze is a grid of chars:
//! * `'#'` wall, `'.'` open floor, `'S'` start, `'E'` exit
//!
//! You can move up, down, left or right (no diagonals).
//!
//! Return the **shortest** path from S to E as a list of `(row, col)`,
//! including both S and E, or `None` if E can't be reached.
//!
//! **For the visualizer:** push every cell you explore (when you take it
//! off your queue/stack) onto `visited`. The arcade animates your search
//! spreading through the maze, then draws your path.

pub fn solve_maze(maze: &[Vec<char>], visited: &mut Vec<(usize, usize)>) -> Option<Vec<(usize, usize)>> {
    todo!()
}
