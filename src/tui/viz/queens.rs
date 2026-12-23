use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::eight_queens::{count_n_queens, solve_n_queens};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Speed};

pub struct QueensViz {
    n: usize,
    run: Outcome<(Option<Vec<usize>>, Vec<Vec<usize>>)>,
    frame: usize,
    playing: bool,
    speed: Speed,
    count: Option<Outcome<usize>>,
}

impl QueensViz {
    pub fn new() -> Self {
        let mut v = QueensViz { n: 8, run: Outcome::Todo, frame: 0, playing: true, speed: Speed::new(1), count: None };
        v.compute();
        v
    }

    fn compute(&mut self) {
        let n = self.n;
        self.run = ui::call(move || {
            let mut trace = Vec::new();
            let s = solve_n_queens(n, &mut trace);
            trace.truncate(300_000);
            (s, trace)
        });
        self.frame = 0;
        self.playing = true;
        self.count = None;
    }

    fn trace_len(&self) -> usize {
        match &self.run {
            Outcome::Ok((_, t)) => t.len(),
            _ => 0,
        }
    }
}

impl Viz for QueensViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("Space", "play/pause"), ("s", "step"), ("e", "jump to end"), ("+/-", "board size"), ("[ ]", "speed"), ("c", "count solutions")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let len = self.trace_len();
        match key.code {
            KeyCode::Char(' ') => {
                if self.frame >= len {
                    self.frame = 0;
                }
                self.playing = !self.playing;
            }
            KeyCode::Char('s') | KeyCode::Right => {
                self.playing = false;
                self.frame = (self.frame + 1).min(len);
            }
            KeyCode::Left => {
                self.playing = false;
                self.frame = self.frame.saturating_sub(1);
            }
            KeyCode::Char('e') => self.frame = len,
            KeyCode::Char('r') => {
                self.frame = 0;
                self.playing = true;
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.n = (self.n + 1).min(12);
                self.compute();
            }
            KeyCode::Char('-') => {
                self.n = self.n.saturating_sub(1).max(1);
                self.compute();
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            KeyCode::Char('c') => {
                let n = self.n;
                self.count = Some(ui::call(move || count_n_queens(n)));
            }
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.playing {
            let len = self.trace_len();
            self.frame = (self.frame + self.speed.steps()).min(len);
            if self.frame == len {
                self.playing = false;
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [board_area, side] = Layout::horizontal([Constraint::Min(20), Constraint::Length(44)]).areas(area);
        let (solution, trace) = match &self.run {
            Outcome::Ok((s, t)) => (s, t),
            other => {
                f.render_widget(ui::panel("N-Queens"), area);
                return ui::issue_box(f, area, &ui::issue(other, "solve_n_queens").unwrap());
            }
        };
        let n = self.n;
        let at_end = self.frame >= trace.len();
        let empty = Vec::new();
        let queens: &Vec<usize> = if at_end {
            solution.as_ref().or(trace.last()).unwrap_or(&empty)
        } else {
            &trace[self.frame]
        };

        // board
        let block = ui::panel(&format!("{n} × {n} board"));
        let inner = block.inner(board_area);
        f.render_widget(block, board_area);
        let (cw, ch) = if n * 6 <= inner.width as usize && n * 3 <= inner.height as usize {
            (6, 3)
        } else if n * 4 <= inner.width as usize && n * 2 <= inner.height as usize {
            (4, 2)
        } else {
            (2, 1)
        };
        let qpos: Vec<(usize, usize)> = queens.iter().enumerate().map(|(r, &c)| (r, c)).collect();
        let mut lines = Vec::new();
        for r in 0..n {
            for sub in 0..ch {
                let mut spans = Vec::new();
                for c in 0..n {
                    let light = (r + c) % 2 == 0;
                    let is_queen = qpos.contains(&(r, c));
                    let attacked = qpos.iter().any(|&q| q != (r, c) && q.0 != r && oracle::queens_conflict(q, (r, c)))
                        || qpos.iter().any(|&q| q.0 == r && q.1 != c);
                    let bg = if is_queen && attacked {
                        Color::Red
                    } else if attacked {
                        if light { Color::Indexed(181) } else { Color::Indexed(131) }
                    } else if light {
                        Color::Indexed(187)
                    } else {
                        Color::Indexed(137)
                    };
                    let text = if is_queen && sub == ch / 2 { "♛" } else { " " };
                    spans.push(Span::styled(format!("{text:^cw$}"), Style::new().bg(bg).fg(Color::Black).bold()));
                }
                lines.push(Line::from(spans));
            }
        }
        let bw = (n * cw) as u16;
        let bh = (n * ch) as u16;
        f.render_widget(Paragraph::new(lines), ui::centered(inner, bw, bh));

        // side panel
        let mut info = vec![
            Line::from(format!("Step {}/{}   speed {}", self.frame.min(trace.len()), trace.len(), self.speed.label())),
            Line::from(format!("Queens on the board: {}", queens.len())),
            Line::from(""),
        ];
        if trace.is_empty() {
            info.push(Line::from("No trace recorded. Push queens.clone() onto trace each time you place or remove a queen to see your backtracking animated.").fg(Color::Yellow));
            info.push(Line::from(""));
        }
        if at_end {
            match solution {
                Some(q) => match oracle::queens_check(n, q) {
                    Ok(()) => info.push(Line::from(vec![Span::raw(format!("Solution {q:?}")), ui::verdict(true)])),
                    Err(e) => info.push(Line::from(format!("✘ {e}")).fg(Color::Red)),
                },
                None => {
                    let ok = oracle::QUEENS_COUNTS[n] == 0;
                    info.push(Line::from(vec![Span::raw("Your solver says: no solution"), ui::verdict(ok)]));
                }
            }
        } else {
            info.push(Line::from("Searching… (red squares are attacked)").fg(Color::Cyan));
        }
        info.push(Line::from(""));
        info.push(Line::from(format!("Known solution count for n={n}: {}", oracle::QUEENS_COUNTS[n])).fg(Color::DarkGray));
        match &self.count {
            None => info.push(Line::from("Press c to run your count_n_queens").fg(Color::DarkGray)),
            Some(Outcome::Ok(c)) => info.push(Line::from(vec![
                Span::raw(format!("count_n_queens({n}) → {c}")),
                ui::verdict(*c == oracle::QUEENS_COUNTS[n]),
            ])),
            Some(o) => info.push(Line::from(ui::issue(o, "count_n_queens").unwrap()).fg(Color::Yellow)),
        }
        f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(ui::panel("Backtracking")), side);
    }
}
