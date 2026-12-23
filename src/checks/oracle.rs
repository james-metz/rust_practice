//! Reference answers and validators used by the checks and visualizers.
//!
//! ⚠ SPOILER WARNING: some of these are full solutions. Don't read this file
//! unless you want the answers. (Use the Hints tab in the arcade instead.)

use std::collections::VecDeque;

pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".into(),
        (0, _) => "Fizz".into(),
        (_, 0) => "Buzz".into(),
        _ => n.to_string(),
    }
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n < 4 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut i = 3;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    true
}

pub fn factorial(n: u32) -> Option<u128> {
    (1..=n as u128).try_fold(1u128, |acc, k| acc.checked_mul(k))
}

/// Lowercased letters and digits only.
pub fn normalize(s: &str) -> Vec<char> {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn is_palindrome(s: &str) -> bool {
    let v = normalize(s);
    v.iter().eq(v.iter().rev())
}

pub fn is_anagram(a: &str, b: &str) -> bool {
    let mut x = normalize(a);
    let mut y = normalize(b);
    x.sort_unstable();
    y.sort_unstable();
    x == y
}

pub fn longest_palindrome(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let (mut best_start, mut best_len) = (0usize, 0usize);
    // centers in left-to-right order: i (odd), then between i and i+1 (even)
    for center in 0..(2 * n).saturating_sub(1).max(if n > 0 { 1 } else { 0 }) {
        let (mut lo, mut hi) = (center / 2, center / 2 + center % 2);
        if hi >= n {
            continue;
        }
        let mut found = None;
        loop {
            if c[lo] != c[hi] {
                break;
            }
            found = Some((lo, hi));
            if lo == 0 || hi + 1 >= n {
                break;
            }
            lo -= 1;
            hi += 1;
        }
        if let Some((l, h)) = found {
            if h - l + 1 > best_len {
                best_start = l;
                best_len = h - l + 1;
            }
        }
    }
    c[best_start..best_start + best_len].iter().collect()
}

// ---------- Tower of Hanoi ----------

/// Pegs with discs numbered 1 (smallest) to n, bottom of each Vec = bottom of peg.
pub fn hanoi_start(n: u32, from: usize) -> Vec<Vec<u32>> {
    let mut pegs = vec![Vec::new(); 3];
    pegs[from] = (1..=n).rev().collect();
    pegs
}

pub fn hanoi_apply(pegs: &mut [Vec<u32>], (a, b): (usize, usize)) -> Result<(), String> {
    if a > 2 || b > 2 {
        return Err("pegs are numbered 0, 1 and 2".into());
    }
    if a == b {
        return Err("moves a disc onto the same peg it came from".into());
    }
    let disc = *pegs[a].last().ok_or(format!("peg {a} is empty"))?;
    if let Some(&top) = pegs[b].last() {
        if top < disc {
            return Err(format!("puts disc {disc} on top of smaller disc {top}"));
        }
    }
    pegs[a].pop();
    pegs[b].push(disc);
    Ok(())
}

pub fn hanoi_check(n: u32, from: usize, to: usize, moves: &[(usize, usize)]) -> Result<(), String> {
    let mut pegs = hanoi_start(n, from);
    for (i, &m) in moves.iter().enumerate() {
        hanoi_apply(&mut pegs, m).map_err(|e| format!("move #{} {:?} {e}", i + 1, m))?;
    }
    if pegs[to].len() != n as usize {
        return Err(format!(
            "after all {} moves the pegs are {pegs:?}; all {n} discs should end up on peg {to}",
            moves.len()
        ));
    }
    Ok(())
}

// ---------- N-Queens ----------

/// Known number of solutions for n = 0..=12.
pub const QUEENS_COUNTS: [usize; 13] = [1, 1, 0, 0, 2, 10, 4, 40, 92, 352, 724, 2680, 14200];

pub fn queens_conflict(a: (usize, usize), b: (usize, usize)) -> bool {
    a.1 == b.1 || a.0.abs_diff(b.0) == a.1.abs_diff(b.1)
}

pub fn queens_check(n: usize, queens: &[usize]) -> Result<(), String> {
    if queens.len() != n {
        return Err(format!("expected {n} queens, got {} ({queens:?})", queens.len()));
    }
    for (r, &c) in queens.iter().enumerate() {
        if c >= n {
            return Err(format!("queen in row {r} is at column {c}, off the {n}x{n} board"));
        }
        for (r2, &c2) in queens.iter().enumerate().skip(r + 1) {
            if queens_conflict((r, c), (r2, c2)) {
                return Err(format!(
                    "queens at (row {r}, col {c}) and (row {r2}, col {c2}) attack each other: {queens:?}"
                ));
            }
        }
    }
    Ok(())
}

// ---------- Knight's tour ----------

pub fn is_knight_step(a: (usize, usize), b: (usize, usize)) -> bool {
    let (dr, dc) = (a.0.abs_diff(b.0), a.1.abs_diff(b.1));
    (dr == 1 && dc == 2) || (dr == 2 && dc == 1)
}

pub fn knight_moves(n: usize, (r, c): (usize, usize)) -> Vec<(usize, usize)> {
    const D: [(i64, i64); 8] = [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
    D.iter()
        .map(|(dr, dc)| (r as i64 + dr, c as i64 + dc))
        .filter(|&(r, c)| r >= 0 && c >= 0 && (r as usize) < n && (c as usize) < n)
        .map(|(r, c)| (r as usize, c as usize))
        .collect()
}

pub fn knights_check(n: usize, start: (usize, usize), path: &[(usize, usize)]) -> Result<(), String> {
    if path.len() != n * n {
        return Err(format!("tour has {} squares, but a {n}x{n} board has {}", path.len(), n * n));
    }
    if path[0] != start {
        return Err(format!("tour starts at {:?} instead of {start:?}", path[0]));
    }
    let mut seen = vec![vec![false; n]; n];
    for (i, &(r, c)) in path.iter().enumerate() {
        if r >= n || c >= n {
            return Err(format!("step {i} {:?} is off the board", (r, c)));
        }
        if seen[r][c] {
            return Err(format!("step {i} revisits {:?}", (r, c)));
        }
        seen[r][c] = true;
        if i > 0 && !is_knight_step(path[i - 1], (r, c)) {
            return Err(format!("step {i}: {:?} -> {:?} isn't a knight move", path[i - 1], (r, c)));
        }
    }
    Ok(())
}

// ---------- Game of life ----------

pub fn life_step(grid: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let rows = grid.len();
    (0..rows)
        .map(|r| {
            let cols = grid[r].len();
            (0..cols)
                .map(|c| {
                    let mut n = 0;
                    for dr in [-1i64, 0, 1] {
                        for dc in [-1i64, 0, 1] {
                            if dr == 0 && dc == 0 {
                                continue;
                            }
                            let (rr, cc) = (r as i64 + dr, c as i64 + dc);
                            if rr >= 0 && cc >= 0 && (rr as usize) < rows && (cc as usize) < grid[rr as usize].len() && grid[rr as usize][cc as usize] {
                                n += 1;
                            }
                        }
                    }
                    matches!((grid[r][c], n), (true, 2) | (_, 3))
                })
                .collect()
        })
        .collect()
}

// ---------- Maze ----------

pub fn maze_find(maze: &[Vec<char>], ch: char) -> Option<(usize, usize)> {
    maze.iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|&c| c == ch).map(|c| (r, c)))
}

/// Length (in cells, counting S and E) of the shortest path, if any.
pub fn maze_bfs(maze: &[Vec<char>]) -> Option<usize> {
    let start = maze_find(maze, 'S')?;
    let mut dist = vec![vec![usize::MAX; maze.first()?.len()]; maze.len()];
    let mut q = VecDeque::from([start]);
    dist[start.0][start.1] = 1;
    while let Some((r, c)) = q.pop_front() {
        if maze[r][c] == 'E' {
            return Some(dist[r][c]);
        }
        for (dr, dc) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
            let (nr, nc) = (r as i64 + dr, c as i64 + dc);
            if nr < 0 || nc < 0 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if nr < maze.len() && nc < maze[nr].len() && maze[nr][nc] != '#' && dist[nr][nc] == usize::MAX {
                dist[nr][nc] = dist[r][c] + 1;
                q.push_back((nr, nc));
            }
        }
    }
    None
}

pub fn maze_path_check(maze: &[Vec<char>], path: &[(usize, usize)]) -> Result<(), String> {
    let Some(&first) = path.first() else {
        return Err("path is empty".into());
    };
    let at = |p: (usize, usize)| maze.get(p.0).and_then(|row| row.get(p.1)).copied();
    if at(first) != Some('S') {
        return Err(format!("path starts at {first:?}, not at S"));
    }
    let last = *path.last().unwrap();
    if at(last) != Some('E') {
        return Err(format!("path ends at {last:?}, not at E"));
    }
    for (i, &p) in path.iter().enumerate() {
        match at(p) {
            None => return Err(format!("step {i} {p:?} is outside the maze")),
            Some('#') => return Err(format!("step {i} {p:?} walks through a wall")),
            _ => {}
        }
        if i > 0 {
            let q = path[i - 1];
            if q.0.abs_diff(p.0) + q.1.abs_diff(p.1) != 1 {
                return Err(format!("step {i}: {q:?} -> {p:?} isn't a single up/down/left/right move"));
            }
        }
    }
    Ok(())
}

// ---------- Sudoku ----------

pub type Board = [[u8; 9]; 9];

pub const PUZZLES: &[(&str, &str)] = &[
    ("Classic", "530070000600195000098000060800060003400803001700020006060000280000419005000080079"),
    ("Euler #1", "003020600900305001001806400008102900700000008006708200002609500800203009005010300"),
    ("Arto Inkala's \"hardest\"", "800000000003600000070090200050007000000045700000100030001000068068000500090000400"),
    ("Impossible (trick!)", "123456780000000009000000000000000000000000000000000000000000000000000000000000000"),
];

pub fn parse_sudoku(s: &str) -> Board {
    let mut b = [[0u8; 9]; 9];
    for (i, ch) in s.chars().filter(|c| c.is_ascii_digit() || *c == '.').take(81).enumerate() {
        b[i / 9][i % 9] = ch.to_digit(10).unwrap_or(0) as u8;
    }
    b
}

pub fn can_place(b: &Board, r: usize, c: usize, d: u8) -> bool {
    for i in 0..9 {
        if (i != c && b[r][i] == d) || (i != r && b[i][c] == d) {
            return false;
        }
    }
    let (br, bc) = (r / 3 * 3, c / 3 * 3);
    for rr in br..br + 3 {
        for cc in bc..bc + 3 {
            if (rr, cc) != (r, c) && b[rr][cc] == d {
                return false;
            }
        }
    }
    true
}

pub fn sudoku_check(solved: &Board, givens: &Board) -> Result<(), String> {
    for r in 0..9 {
        for c in 0..9 {
            let d = solved[r][c];
            if givens[r][c] != 0 && givens[r][c] != d {
                return Err(format!("cell ({r},{c}) was given as {} but you changed it to {d}", givens[r][c]));
            }
            if !(1..=9).contains(&d) {
                return Err(format!("cell ({r},{c}) is {d}; every cell should be 1-9"));
            }
            if !can_place(solved, r, c, d) {
                return Err(format!("the {d} at ({r},{c}) clashes with its row, column or box"));
            }
        }
    }
    Ok(())
}
