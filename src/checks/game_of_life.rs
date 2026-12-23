use super::CheckResult;
use crate::problems::game_of_life::{count_neighbors, next_generation};

fn grid(rows: &[&str]) -> Vec<Vec<bool>> {
    rows.iter().map(|r| r.chars().map(|c| c == '#').collect()).collect()
}

fn show(g: &[Vec<bool>]) -> String {
    g.iter()
        .map(|r| r.iter().map(|&b| if b { '#' } else { '.' }).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n            ")
}

fn expect_next(before: &[&str], after: &[&str]) -> CheckResult {
    let got = next_generation(&grid(before));
    let want = grid(after);
    if got != want {
        return Err(format!(
            "next_generation of\n            {}\n  expected: {}\n       got: {}",
            show(&grid(before)),
            show(&want),
            show(&got)
        ));
    }
    Ok(())
}

fn neighbors_in_the_middle() -> CheckResult {
    ensure_eq!(count_neighbors(&grid(&["###", "#.#", "###"]), 1, 1), 8, "center of a ring of 8");
    ensure_eq!(count_neighbors(&grid(&["###", "###", "###"]), 1, 1), 8, "don't count the cell itself");
    ensure_eq!(count_neighbors(&grid(&["...", ".#.", "..."]), 1, 1), 0, "lone cell has no neighbours");
    ensure_eq!(count_neighbors(&grid(&["#..", "...", "..#"]), 1, 1), 2, "diagonals count");
    Ok(())
}

fn neighbors_on_edges() -> CheckResult {
    let full = grid(&["###", "###", "###"]);
    ensure_eq!(count_neighbors(&full, 0, 0), 3, "corner of a full 3x3 grid");
    ensure_eq!(count_neighbors(&full, 0, 1), 5, "top edge of a full 3x3 grid");
    ensure_eq!(count_neighbors(&full, 2, 2), 3, "bottom-right corner");
    ensure_eq!(count_neighbors(&grid(&["#"]), 0, 0), 0, "1x1 grid");
    Ok(())
}

fn lonely_cell_dies() -> CheckResult {
    expect_next(&["...", ".#.", "..."], &["...", "...", "..."])
}

fn block_is_stable() -> CheckResult {
    expect_next(&["....", ".##.", ".##.", "...."], &["....", ".##.", ".##.", "...."])
}

fn blinker_oscillates() -> CheckResult {
    let v = [".....", "..#..", "..#..", "..#..", "....."];
    let h = [".....", ".....", ".###.", ".....", "....."];
    expect_next(&v, &h)?;
    expect_next(&h, &v)
}

fn glider_glides() -> CheckResult {
    let start = grid(&[".#....", "..#...", "###...", "......", "......", "......"]);
    let mut g = start.clone();
    for _ in 0..4 {
        g = next_generation(&g);
    }
    let want = grid(&["......", "..#...", "...#..", ".###..", "......", "......"]);
    if g != want {
        return Err(format!(
            "after 4 generations a glider should move one cell down-right\n  expected: {}\n       got: {}",
            show(&want),
            show(&g)
        ));
    }
    Ok(())
}

fn keeps_grid_shape() -> CheckResult {
    let g = next_generation(&grid(&["#.#.#", ".#.#.", "#.#.#"]));
    ensure_eq!(g.len(), 3, "number of rows");
    ensure!(g.iter().all(|r| r.len() == 5), "every row should still have 5 columns: {g:?}");
    expect_next(&["#.#.#", ".#.#.", "#.#.#"], &[".###.", "#...#", ".###."])
}

register!(
    neighbors_in_the_middle,
    neighbors_on_edges,
    lonely_cell_dies,
    block_is_stable,
    blinker_oscillates,
    glider_glides,
    keeps_grid_shape,
);
