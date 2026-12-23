use std::collections::BTreeSet;

use super::{oracle, CheckResult};
use crate::problems::knights_tour::{knight_moves, knights_tour};

fn moves_set(n: usize, p: (usize, usize)) -> BTreeSet<(usize, usize)> {
    knight_moves(n, p).into_iter().collect()
}

fn knight_moves_corner() -> CheckResult {
    ensure_eq!(moves_set(8, (0, 0)), BTreeSet::from([(1, 2), (2, 1)]), "knight_moves(8, (0, 0))");
    ensure_eq!(moves_set(8, (7, 7)), BTreeSet::from([(5, 6), (6, 5)]), "knight_moves(8, (7, 7))");
    Ok(())
}

fn knight_moves_center_and_edge() -> CheckResult {
    for (n, p) in [(8, (3, 3)), (8, (0, 1)), (5, (2, 2)), (3, (1, 1)), (1, (0, 0))] {
        let want: BTreeSet<_> = oracle::knight_moves(n, p).into_iter().collect();
        ensure_eq!(moves_set(n, p), want, "knight_moves({n}, {p:?})");
    }
    let dup = knight_moves(8, (4, 4));
    ensure_eq!(dup.len(), 8, "knight_moves(8, (4, 4)) should have 8 moves (no duplicates)");
    Ok(())
}

fn check_tour(n: usize, start: (usize, usize)) -> CheckResult {
    match knights_tour(n, start) {
        None => Err(format!("knights_tour({n}, {start:?}) returned None, but a tour exists")),
        Some(path) => oracle::knights_check(n, start, &path).map_err(|e| format!("knights_tour({n}, {start:?}): {e}")),
    }
}

fn one_by_one() -> CheckResult {
    ensure_eq!(knights_tour(1, (0, 0)), Some(vec![(0usize, 0usize)]), "knights_tour(1, (0, 0))");
    Ok(())
}

fn impossible_boards() -> CheckResult {
    ensure_eq!(knights_tour(3, (0, 0)), None, "knights_tour(3, (0, 0)): no tour exists");
    ensure_eq!(knights_tour(4, (0, 0)), None, "knights_tour(4, (0, 0)): no tour exists");
    Ok(())
}

fn five_by_five() -> CheckResult {
    check_tour(5, (0, 0))?;
    check_tour(5, (2, 2))
}

fn six_by_six() -> CheckResult {
    check_tour(6, (2, 3))
}

fn eight_by_eight() -> CheckResult {
    check_tour(8, (0, 0))?;
    check_tour(8, (3, 4))
}

register!(
    knight_moves_corner,
    knight_moves_center_and_edge,
    one_by_one,
    impossible_boards,
    five_by_five,
    six_by_six,
    eight_by_eight,
);
