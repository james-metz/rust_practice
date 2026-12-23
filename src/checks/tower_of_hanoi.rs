use super::{oracle, CheckResult};
use crate::problems::tower_of_hanoi::hanoi;

fn solve(n: u32, from: usize, to: usize, via: usize) -> Vec<(usize, usize)> {
    let mut moves = Vec::new();
    hanoi(n, from, to, via, &mut moves);
    moves
}

fn solved_optimally(n: u32, from: usize, to: usize, via: usize) -> CheckResult {
    let moves = solve(n, from, to, via);
    oracle::hanoi_check(n, from, to, &moves).map_err(|e| format!("hanoi({n}, {from}, {to}, {via}): {e}"))?;
    ensure_eq!(moves.len(), (1usize << n) - 1, "number of moves for {n} discs (optimal is 2^n - 1)");
    Ok(())
}

fn zero_discs() -> CheckResult {
    ensure_eq!(solve(0, 0, 2, 1), Vec::<(usize, usize)>::new(), "hanoi(0, 0, 2, 1) should make no moves");
    Ok(())
}

fn one_disc() -> CheckResult {
    ensure_eq!(solve(1, 0, 2, 1), vec![(0usize, 2usize)], "hanoi(1, 0, 2, 1)");
    Ok(())
}

fn two_discs() -> CheckResult {
    ensure_eq!(solve(2, 0, 2, 1), vec![(0usize, 1usize), (0, 2), (1, 2)], "hanoi(2, 0, 2, 1)");
    Ok(())
}

fn three_discs() -> CheckResult {
    solved_optimally(3, 0, 2, 1)
}

fn ten_discs() -> CheckResult {
    solved_optimally(10, 0, 2, 1)
}

fn other_peg_orders() -> CheckResult {
    solved_optimally(4, 2, 0, 1)?;
    solved_optimally(5, 1, 2, 0)
}

register!(zero_discs, one_disc, two_discs, three_discs, ten_discs, other_peg_orders);
