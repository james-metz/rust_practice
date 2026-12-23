use super::{oracle, CheckResult};
use crate::problems::maze_solver::solve_maze;

fn parse(rows: &[&str]) -> Vec<Vec<char>> {
    rows.iter().map(|r| r.chars().collect()).collect()
}

fn check(rows: &[&str]) -> CheckResult {
    let maze = parse(rows);
    let mut visited = Vec::new();
    let got = solve_maze(&maze, &mut visited);
    match (got, oracle::maze_bfs(&maze)) {
        (None, None) => Ok(()),
        (Some(p), None) => Err(format!("found a path {p:?} but E is unreachable in\n  {}", rows.join("\n  "))),
        (None, Some(len)) => Err(format!(
            "returned None, but there's a path of {len} cells in\n  {}",
            rows.join("\n  ")
        )),
        (Some(p), Some(len)) => {
            oracle::maze_path_check(&maze, &p)?;
            ensure_eq!(
                p.len(),
                len,
                "path length in cells, including S and E. Yours isn't the shortest (hint: BFS finds shortest paths, DFS doesn't)"
            );
            Ok(())
        }
    }
}

fn neighbours() -> CheckResult {
    check(&["SE"])
}

fn straight_corridor() -> CheckResult {
    check(&["S....E"])
}

fn around_the_walls() -> CheckResult {
    check(&["S.#....", ".##.##.", "...#..E", "#.....#"])
}

fn no_way_out() -> CheckResult {
    check(&["S.#..", "..#.E", "..#.."])
}

fn shortest_of_several_routes() -> CheckResult {
    check(&[
        "S...#.....",
        ".##.#.###.",
        ".#..#...#.",
        ".#.###.##.",
        ".#........",
        ".####.###.",
        "......#..E",
    ])
}

fn big_open_room() -> CheckResult {
    let mut rows = vec![".".repeat(25); 25];
    rows[0].replace_range(0..1, "S");
    rows[24].replace_range(24..25, "E");
    let refs: Vec<&str> = rows.iter().map(|s| s.as_str()).collect();
    check(&refs)
}

fn records_visited_cells() -> CheckResult {
    let maze = parse(&["S.#....", ".##.##.", "...#..E", "#.....#"]);
    let mut visited = Vec::new();
    solve_maze(&maze, &mut visited);
    ensure!(!visited.is_empty(), "visited is empty: push every cell you explore so the visualizer can animate your search");
    ensure!(visited.contains(&(0, 0)), "visited should include the start cell (0, 0)");
    ensure!(
        visited.iter().all(|&(r, c)| maze.get(r).and_then(|row| row.get(c)).is_some_and(|&ch| ch != '#')),
        "visited contains a wall or out-of-bounds cell: {visited:?}"
    );
    Ok(())
}

register!(
    neighbours,
    straight_corridor,
    around_the_walls,
    no_way_out,
    shortest_of_several_routes,
    big_open_room,
    records_visited_cells,
);
