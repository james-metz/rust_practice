use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::game_of_life::{count_neighbors, next_generation};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Rng, Speed};

type Grid = Vec<Vec<bool>>;

pub struct LifeViz {
    rng: Rng,
    grid: Grid,
    /// cells where your next_generation disagreed with the real rules
    wrong: Vec<(usize, usize)>,
    generation: u64,
    playing: bool,
    speed: Speed,
    cursor: (usize, usize),
    error: Option<String>,
    neighbors: Option<Outcome<usize>>,
    initialized: bool,
}

impl LifeViz {
    pub fn new() -> Self {
        LifeViz {
            rng: Rng::new(),
            grid: vec![],
            wrong: vec![],
            generation: 0,
            playing: false,
            speed: Speed::new(-2),
            cursor: (0, 0),
            error: None,
            neighbors: None,
            initialized: false,
        }
    }

    fn dims(&self) -> (usize, usize) {
        (self.grid.len(), self.grid.first().map_or(0, |r| r.len()))
    }

    fn resize(&mut self, rows: usize, cols: usize) {
        let mut g = vec![vec![false; cols]; rows];
        for (r, row) in self.grid.iter().enumerate().take(rows) {
            for (c, &v) in row.iter().enumerate().take(cols) {
                g[r][c] = v;
            }
        }
        self.grid = g;
        self.cursor = (self.cursor.0.min(rows.saturating_sub(1)), self.cursor.1.min(cols.saturating_sub(1)));
    }

    fn randomize(&mut self) {
        let (rows, cols) = self.dims();
        for r in 0..rows {
            for c in 0..cols {
                self.grid[r][c] = self.rng.chance(0.25);
            }
        }
        self.after_change();
        self.generation = 0;
    }

    fn after_change(&mut self) {
        self.wrong.clear();
        self.error = None;
        self.refresh_neighbors();
    }

    fn refresh_neighbors(&mut self) {
        if self.grid.is_empty() {
            return;
        }
        let g = self.grid.clone();
        let (r, c) = self.cursor;
        self.neighbors = Some(ui::call_quick(move || count_neighbors(&g, r, c)));
    }

    fn step(&mut self) {
        let g = self.grid.clone();
        match ui::call_quick(move || next_generation(&g)) {
            Outcome::Ok(next) => {
                let (rows, cols) = self.dims();
                if next.len() != rows || next.iter().any(|r| r.len() != cols) {
                    self.error = Some(format!("next_generation returned a grid of the wrong size (expected {rows} x {cols})"));
                    self.playing = false;
                    return;
                }
                let truth = oracle::life_step(&self.grid);
                self.wrong = (0..rows)
                    .flat_map(|r| (0..cols).map(move |c| (r, c)))
                    .filter(|&(r, c)| next[r][c] != truth[r][c])
                    .collect();
                self.grid = next;
                self.generation += 1;
                self.refresh_neighbors();
            }
            other => {
                self.error = ui::issue(&other, "next_generation");
                self.playing = false;
            }
        }
    }

    fn glider(&mut self) {
        let (rows, cols) = self.dims();
        let (r0, c0) = self.cursor;
        for (dr, dc) in [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)] {
            let (r, c) = (r0 + dr, c0 + dc);
            if r < rows && c < cols {
                self.grid[r][c] = true;
            }
        }
        self.after_change();
    }
}

impl Viz for LifeViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("Space", "run/pause"),
            ("s", "step"),
            ("arrows", "cursor"),
            ("Enter", "toggle cell"),
            ("g", "glider"),
            ("r", "random"),
            ("c", "clear"),
            ("[ ]", "speed"),
        ]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let (rows, cols) = self.dims();
        if rows == 0 {
            return;
        }
        let (r, c) = self.cursor;
        match key.code {
            KeyCode::Char(' ') => {
                self.error = None;
                self.playing = !self.playing;
            }
            KeyCode::Char('s') => {
                self.playing = false;
                self.step();
            }
            KeyCode::Char('r') => self.randomize(),
            KeyCode::Char('c') => {
                self.grid = vec![vec![false; cols]; rows];
                self.generation = 0;
                self.after_change();
            }
            KeyCode::Char('g') => self.glider(),
            KeyCode::Enter | KeyCode::Char('x') => {
                self.grid[r][c] = !self.grid[r][c];
                self.after_change();
            }
            KeyCode::Up => self.cursor = (r.saturating_sub(1), c),
            KeyCode::Down => self.cursor = ((r + 1).min(rows - 1), c),
            KeyCode::Left => self.cursor = (r, c.saturating_sub(1)),
            KeyCode::Right => self.cursor = (r, (c + 1).min(cols - 1)),
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
        if matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right) {
            self.refresh_neighbors();
        }
    }

    fn tick(&mut self) {
        if self.playing {
            for _ in 0..self.speed.steps().min(4) {
                self.step();
                if !self.playing {
                    break;
                }
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [top, board] = Layout::vertical([Constraint::Length(3), Constraint::Min(3)]).areas(area);
        let block = ui::panel("Game of Life   (red = your rules got this cell wrong)");
        let inner = block.inner(board);
        let (rows, cols) = (inner.height as usize, (inner.width / 2) as usize);
        if (rows, cols) != self.dims() {
            self.resize(rows, cols);
            if !self.initialized {
                self.initialized = true;
                self.randomize();
            }
        }
        let population: usize = self.grid.iter().map(|r| r.iter().filter(|&&b| b).count()).sum();
        let (cr, cc) = self.cursor;
        let mut spans = vec![Span::raw(format!(
            " Gen {} · population {population} · speed {} · ",
            self.generation,
            self.speed.label()
        ))];
        if rows > 0 && cols > 0 {
            let truth = {
                let g = &self.grid;
                let mut n = 0;
                for dr in [-1i64, 0, 1] {
                    for dc in [-1i64, 0, 1] {
                        let (r, c) = (cr as i64 + dr, cc as i64 + dc);
                        if (dr, dc) != (0, 0) && r >= 0 && c >= 0 && (r as usize) < rows && (c as usize) < cols && g[r as usize][c as usize] {
                            n += 1;
                        }
                    }
                }
                n
            };
            match &self.neighbors {
                Some(Outcome::Ok(n)) => {
                    spans.push(Span::raw(format!("count_neighbors at cursor → {n}")));
                    spans.push(ui::verdict(*n == truth));
                }
                Some(o) => spans.push(Span::styled(ui::issue(o, "count_neighbors").unwrap(), Style::new().fg(Color::Yellow))),
                None => {}
            }
        }
        if !self.wrong.is_empty() {
            spans.push(Span::styled(format!("   ✘ {} wrong cells last step", self.wrong.len()), Style::new().fg(Color::Red)));
        }
        f.render_widget(Paragraph::new(Line::from(spans)).block(ui::panel("Life")), top);

        f.render_widget(block, board);
        let mut lines = Vec::with_capacity(rows);
        for r in 0..rows {
            let mut spans = Vec::with_capacity(cols);
            for c in 0..cols {
                let alive = self.grid[r][c];
                let wrong = self.wrong.contains(&(r, c));
                let here = (r, c) == self.cursor;
                let (text, style) = match (alive, wrong, here) {
                    (_, _, true) if alive => ("██", Style::new().fg(Color::Yellow)),
                    (_, _, true) => ("[]", Style::new().fg(Color::Yellow)),
                    (true, true, _) => ("██", Style::new().fg(Color::Red)),
                    (false, true, _) => ("░░", Style::new().fg(Color::Red)),
                    (true, false, _) => ("██", Style::new().fg(Color::Green)),
                    (false, false, _) => ("  ", Style::new()),
                };
                spans.push(Span::styled(text, style));
            }
            lines.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(lines), inner);
        if let Some(e) = &self.error {
            ui::issue_box(f, inner, e);
        }
    }
}
