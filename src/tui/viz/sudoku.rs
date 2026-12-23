use std::time::Instant;

use practice::checks::oracle::{self, Board, PUZZLES};
use practice::guard::Outcome;
use practice::problems::sudoku::{is_valid_placement, solve_sudoku};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui;

pub struct SudokuViz {
    puzzle: usize,
    givens: Board,
    board: Board,
    /// cells your is_valid_placement rejected
    bad: [[bool; 9]; 9],
    /// cells filled by your solver
    by_solver: [[bool; 9]; 9],
    cursor: (usize, usize),
    msg: Line<'static>,
}

impl SudokuViz {
    pub fn new() -> Self {
        let mut v = SudokuViz {
            puzzle: 0,
            givens: [[0; 9]; 9],
            board: [[0; 9]; 9],
            bad: [[false; 9]; 9],
            by_solver: [[false; 9]; 9],
            cursor: (0, 2),
            msg: Line::from(""),
        };
        v.load(0);
        v
    }

    fn load(&mut self, i: usize) {
        self.puzzle = i % PUZZLES.len();
        self.givens = oracle::parse_sudoku(PUZZLES[self.puzzle].1);
        self.board = self.givens;
        self.bad = [[false; 9]; 9];
        self.by_solver = [[false; 9]; 9];
        self.msg = Line::from("Type digits to play (your is_valid_placement referees), or press s to run your solver.");
    }

    fn place(&mut self, d: u8) {
        let (r, c) = self.cursor;
        if self.givens[r][c] != 0 {
            self.msg = Line::from("That's a given; you can't change it.").fg(Color::Yellow);
            return;
        }
        self.by_solver = [[false; 9]; 9];
        let mut b = self.board;
        b[r][c] = 0;
        if d == 0 {
            self.board[r][c] = 0;
            self.bad[r][c] = false;
            self.msg = Line::from("");
            return;
        }
        let truth = oracle::can_place(&b, r, c, d);
        match ui::call(move || is_valid_placement(&b, r, c, d)) {
            Outcome::Ok(ok) => {
                self.board[r][c] = d;
                self.bad[r][c] = !ok;
                self.msg = if ok != truth {
                    Line::from(format!(
                        "⚠ your is_valid_placement says {ok} for {d} at ({r},{c}), but the right answer is {truth}"
                    ))
                    .fg(Color::Red)
                } else if ok {
                    Line::from(format!("{d} fits at ({r},{c})")).fg(Color::Green)
                } else {
                    Line::from(format!("{d} clashes with its row, column or box")).fg(Color::Red)
                };
                if self.board.iter().flatten().all(|&x| x != 0) && oracle::sudoku_check(&self.board, &self.givens).is_ok() {
                    self.msg = Line::from("★ You solved it by hand! ★ Press n for the next puzzle.").fg(Color::Yellow).bold();
                }
            }
            other => self.msg = Line::from(ui::issue(&other, "is_valid_placement").unwrap()).fg(Color::Yellow),
        }
    }

    fn solve(&mut self) {
        let mut b = self.givens;
        let started = Instant::now();
        let result = ui::call(move || {
            let ok = solve_sudoku(&mut b);
            (ok, b)
        });
        let ms = started.elapsed().as_millis();
        match result {
            Outcome::Ok((ok, solved)) => {
                self.bad = [[false; 9]; 9];
                self.board = solved;
                for r in 0..9 {
                    for c in 0..9 {
                        self.by_solver[r][c] = self.givens[r][c] == 0 && solved[r][c] != 0;
                    }
                }
                let unsolvable = self.puzzle == PUZZLES.len() - 1;
                self.msg = match (ok, oracle::sudoku_check(&solved, &self.givens)) {
                    (true, Ok(())) => Line::from(vec![Span::raw(format!("solve_sudoku solved it in {ms} ms")), ui::verdict(true)]),
                    (true, Err(e)) => Line::from(format!("✘ solve_sudoku returned true, but {e}")).fg(Color::Red),
                    (false, _) if unsolvable => {
                        Line::from(vec![Span::raw(format!("solve_sudoku says unsolvable ({ms} ms). Correct!")), ui::verdict(true)])
                    }
                    (false, _) => Line::from("✘ solve_sudoku returned false, but this puzzle has a solution").fg(Color::Red),
                };
            }
            other => self.msg = Line::from(ui::issue(&other, "solve_sudoku").unwrap()).fg(Color::Yellow),
        }
    }
}

impl Viz for SudokuViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("arrows", "move"), ("1-9", "place"), ("0/Bksp", "erase"), ("s", "run your solver"), ("c", "clear"), ("n", "next puzzle")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let (r, c) = self.cursor;
        match key.code {
            KeyCode::Up => self.cursor = ((r + 8) % 9, c),
            KeyCode::Down => self.cursor = ((r + 1) % 9, c),
            KeyCode::Left => self.cursor = (r, (c + 8) % 9),
            KeyCode::Right => self.cursor = (r, (c + 1) % 9),
            KeyCode::Char(d @ '0'..='9') => self.place(d as u8 - b'0'),
            KeyCode::Backspace | KeyCode::Delete => self.place(0),
            KeyCode::Char('s') => self.solve(),
            KeyCode::Char('c') => self.load(self.puzzle),
            KeyCode::Char('n') => self.load(self.puzzle + 1),
            _ => {}
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [board_area, side] = Layout::horizontal([Constraint::Min(40), Constraint::Length(44)]).areas(area);
        let block = ui::panel(&format!("Sudoku: {}", PUZZLES[self.puzzle].0));
        let inner = block.inner(board_area);
        f.render_widget(block, board_area);
        let tall = inner.height >= 9 * 2 + 3;
        let cw = 5;
        let sep_h = "─".repeat(cw * 3);
        let sep = Line::from(format!("{sep_h}┼{sep_h}┼{sep_h}")).fg(Color::Indexed(244));
        let mut lines = Vec::new();
        for r in 0..9 {
            if r > 0 && r % 3 == 0 {
                lines.push(sep.clone());
            }
            let mut spans = Vec::new();
            for c in 0..9 {
                if c > 0 && c % 3 == 0 {
                    spans.push(Span::styled("│", Style::new().fg(Color::Indexed(244))));
                }
                let d = self.board[r][c];
                let mut style = if self.givens[r][c] != 0 {
                    Style::new().fg(Color::White).bold()
                } else if self.bad[r][c] {
                    Style::new().fg(Color::White).bg(Color::Red).bold()
                } else if self.by_solver[r][c] {
                    Style::new().fg(Color::Green)
                } else {
                    Style::new().fg(Color::Cyan).bold()
                };
                if (r, c) == self.cursor {
                    style = style.bg(Color::Indexed(25));
                }
                let t = if d == 0 { "·".to_string() } else { d.to_string() };
                spans.push(Span::styled(format!("{t:^cw$}"), style));
            }
            lines.push(Line::from(spans));
            if tall && r % 3 != 2 {
                let blank = " ".repeat(cw * 3);
                lines.push(Line::from(format!("{blank}│{blank}│{blank}")).fg(Color::Indexed(244)));
            }
        }
        let h = lines.len() as u16;
        f.render_widget(Paragraph::new(lines), ui::centered(inner, (cw * 9 + 2) as u16, h));

        let info = vec![
            self.msg.clone(),
            Line::from(""),
            Line::from("white = given · cyan = you · red = your is_valid_placement rejected it · green = your solver").fg(Color::DarkGray),
            Line::from(""),
            Line::from(format!("Puzzle {}/{} (n for next)", self.puzzle + 1, PUZZLES.len())).fg(Color::DarkGray),
            Line::from("The last one is a trick: it has no solution.").fg(Color::DarkGray),
        ];
        f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(ui::panel("Status")), side);
    }
}
