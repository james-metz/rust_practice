use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::maze_solver::solve_maze;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Rng, Speed};

type Pos = (usize, usize);

pub struct MazeViz {
    rng: Rng,
    maze: Vec<Vec<char>>,
    size: (usize, usize),
    run: Outcome<(Vec<Pos>, Option<Vec<Pos>>)>,
    best: Option<usize>,
    step: usize,
    playing: bool,
    speed: Speed,
}

impl MazeViz {
    pub fn new() -> Self {
        MazeViz {
            rng: Rng::new(),
            maze: vec![],
            size: (0, 0),
            run: Outcome::Todo,
            best: None,
            step: 0,
            playing: true,
            speed: Speed::new(0),
        }
    }

    fn generate(&mut self) {
        let (rows, cols) = self.size;
        let mut m = vec![vec!['#'; cols]; rows];
        if rows >= 5 && cols >= 5 {
            // recursive backtracker on odd coordinates
            let mut stack = vec![(1usize, 1usize)];
            m[1][1] = '.';
            while let Some(&(r, c)) = stack.last() {
                let mut dirs = [(0i64, 2i64), (2, 0), (0, -2), (-2, 0)];
                self.rng.shuffle(&mut dirs);
                let next = dirs.iter().find_map(|&(dr, dc)| {
                    let (nr, nc) = (r as i64 + dr, c as i64 + dc);
                    (nr > 0 && nc > 0 && (nr as usize) < rows - 1 && (nc as usize) < cols - 1 && m[nr as usize][nc as usize] == '#')
                        .then_some((nr as usize, nc as usize, dr, dc))
                });
                match next {
                    Some((nr, nc, dr, dc)) => {
                        m[(r as i64 + dr / 2) as usize][(c as i64 + dc / 2) as usize] = '.';
                        m[nr][nc] = '.';
                        stack.push((nr, nc));
                    }
                    None => {
                        stack.pop();
                    }
                }
            }
            // knock out some walls so there are loops (and shortest paths matter)
            for _ in 0..(rows * cols / 25) {
                let r = 1 + self.rng.below(rows - 2);
                let c = 1 + self.rng.below(cols - 2);
                if (r % 2 == 1) != (c % 2 == 1) {
                    m[r][c] = '.';
                }
            }
            m[1][1] = 'S';
            let (er, ec) = ((rows - 2) | 1, (cols - 2) | 1);
            m[er.min(rows - 2)][ec.min(cols - 2)] = 'E';
        }
        self.maze = m;
        self.solve();
    }

    fn solve(&mut self) {
        let m = self.maze.clone();
        self.run = ui::call(move || {
            let mut visited = Vec::new();
            let p = solve_maze(&m, &mut visited);
            visited.truncate(1_000_000);
            (visited, p)
        });
        self.best = oracle::maze_bfs(&self.maze);
        self.step = 0;
        self.playing = true;
    }

    fn total_steps(&self) -> usize {
        match &self.run {
            Outcome::Ok((v, p)) => v.len() + p.as_ref().map_or(0, |p| p.len()),
            _ => 0,
        }
    }
}

impl Viz for MazeViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("n", "new maze"), ("Space", "play/pause"), ("e", "skip to end"), ("r", "replay"), ("[ ]", "speed")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('n') => self.generate(),
            KeyCode::Char(' ') => self.playing = !self.playing,
            KeyCode::Char('e') => self.step = self.total_steps(),
            KeyCode::Char('r') => {
                self.step = 0;
                self.playing = true;
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.playing {
            let total = self.total_steps();
            self.step = (self.step + self.speed.steps()).min(total);
            if self.step == total {
                self.playing = false;
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [top, board] = Layout::vertical([Constraint::Length(4), Constraint::Min(5)]).areas(area);
        let block = ui::panel("Maze   (blue = explored · yellow = your path)");
        let inner = block.inner(board);
        let odd = |x: usize| if x % 2 == 0 { x.saturating_sub(1) } else { x };
        let size = (odd(inner.height as usize).min(61), odd((inner.width / 2) as usize).min(101));
        if size != self.size {
            self.size = size;
            self.generate();
        }

        let (visited, path) = match &self.run {
            Outcome::Ok((v, p)) => (v.as_slice(), p.as_deref()),
            other => {
                f.render_widget(ui::panel("Maze solver"), area);
                return ui::issue_box(f, area, &ui::issue(other, "solve_maze").unwrap());
            }
        };
        let explored = self.step.min(visited.len());
        let path_shown = self.step.saturating_sub(visited.len());
        let done = self.step >= self.total_steps();

        let mut lines = vec![Line::from(format!(
            "Explored {explored}/{} cells · speed {}",
            visited.len(),
            self.speed.label()
        ))];
        if done {
            lines.push(match (path, self.best) {
                (None, None) => Line::from(vec![Span::raw("No path exists, and you said so"), ui::verdict(true)]),
                (None, Some(b)) => Line::from(format!("✘ You returned None, but there's a path of {b} cells")).fg(Color::Red),
                (Some(_), None) => Line::from("✘ You returned a path, but E is unreachable").fg(Color::Red),
                (Some(p), Some(b)) => match oracle::maze_path_check(&self.maze, p) {
                    Err(e) => Line::from(format!("✘ {e}")).fg(Color::Red),
                    Ok(()) if p.len() == b => {
                        Line::from(vec![Span::raw(format!("Path of {} cells, the shortest possible!", p.len())), ui::verdict(true)])
                    }
                    Ok(()) => Line::from(format!("Valid path, but {} cells. The shortest is {b}. (BFS beats DFS here!)", p.len()))
                        .fg(Color::Yellow),
                },
            });
        }
        f.render_widget(Paragraph::new(lines).block(ui::panel("Maze solver")), top);

        f.render_widget(block, board);
        let (rows, cols) = self.size;
        let mut order = vec![vec![usize::MAX; cols]; rows];
        for (i, &(r, c)) in visited[..explored].iter().enumerate() {
            if r < rows && c < cols {
                order[r][c] = order[r][c].min(i);
            }
        }
        let mut on_path = vec![vec![false; cols]; rows];
        if let Some(p) = path {
            for &(r, c) in p.iter().take(path_shown) {
                if r < rows && c < cols {
                    on_path[r][c] = true;
                }
            }
        }
        let frontier = explored.saturating_sub(1);
        let mut out = Vec::new();
        for r in 0..rows {
            let mut spans = Vec::new();
            for c in 0..cols {
                let ch = self.maze[r][c];
                let span = match ch {
                    'S' => Span::styled("S ", Style::new().fg(Color::Black).bg(Color::Green).bold()),
                    'E' => Span::styled("E ", Style::new().fg(Color::Black).bg(Color::Red).bold()),
                    '#' => Span::styled("██", Style::new().fg(Color::Indexed(240))),
                    _ if on_path[r][c] => Span::styled("██", Style::new().fg(Color::Yellow)),
                    _ if order[r][c] != usize::MAX => {
                        let fresh = order[r][c] + 20 > frontier && !done;
                        Span::styled("▒▒", Style::new().fg(if fresh { Color::Cyan } else { Color::Indexed(32) }))
                    }
                    _ => Span::raw("  "),
                };
                spans.push(span);
            }
            out.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(out), inner);
    }
}
