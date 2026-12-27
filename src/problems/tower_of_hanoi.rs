//! # Tower of Hanoi
//!
//! There are three pegs, numbered 0, 1 and 2. `n` discs start stacked on
//! peg `from`, biggest at the bottom. Move them all to peg `to`, using `via`
//! as the spare.
//!
//! Rules: move one disc at a time, and never put a disc on a smaller one.
//!
//! Record each move as `(source_peg, destination_peg)` by pushing onto
//! `moves`. The optimal solution takes `2^n - 1` moves.

pub fn hanoi(n: u32, from: usize, to: usize, via: usize, moves: &mut Vec<(usize, usize)>) {
    if n == 0 {
        return;
    }
    hanoi(n - 1, from, via, to, moves);
    moves.push((from, to));
    hanoi(n - 1, via, to, from, moves);
}
