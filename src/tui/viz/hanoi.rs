use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::tower_of_hanoi::hanoi;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Speed};

const COLORS: [Color; 8] = [
    Color::Red,
    Color::Yellow,
    Color::Green,
    Color::Cyan,
    Color::Blue,
    Color::Magenta,
    Color::LightRed,
    Color::LightGreen,
];

pub struct HanoiViz {
    n: u32,
    moves: Outcome<Vec<(usize, usize)>>,
    step: usize,
    pegs: Vec<Vec<u32>>,
    error: Option<String>,
    playing: bool,
    speed: Speed,
    play_mode: bool,
    held: Option<usize>,
    player_moves: usize,
    msg: String,
}

impl HanoiViz {
    pub fn new() -> Self {
        let mut v = HanoiViz {
            n: 5,
            moves: Outcome::Todo,
            step: 0,
            pegs: vec![],
            error: None,
            playing: false,
            speed: Speed::new(-2),
            play_mode: false,
            held: None,
            player_moves: 0,
            msg: String::new(),
        };
        v.reset();
        v
    }

    fn reset(&mut self) {
        let n = self.n;
        self.pegs = oracle::hanoi_start(n, 0);
        self.moves = ui::call(move || {
            let mut m = Vec::new();
            hanoi(n, 0, 2, 1, &mut m);
            m.truncate(100_000);
            m
        });
        self.step = 0;
        self.error = None;
        self.held = None;
        self.player_moves = 0;
        self.msg = String::new();
        self.playing = !self.play_mode;
    }

    fn advance(&mut self) {
        let Outcome::Ok(moves) = &self.moves else { return };
        if self.error.is_some() || self.step >= moves.len() {
            self.playing = false;
            return;
        }
        let m = moves[self.step];
        match oracle::hanoi_apply(&mut self.pegs, m) {
            Ok(()) => self.step += 1,
            Err(e) => {
                self.error = Some(format!("move #{} ({} → {}) {e}", self.step + 1, m.0 + 1, m.1 + 1));
                self.playing = false;
            }
        }
    }

    fn press_peg(&mut self, p: usize) {
        match self.held {
            None => {
                if self.pegs[p].is_empty() {
                    self.msg = format!("Peg {} is empty.", p + 1);
                } else {
                    self.held = Some(p);
                    self.msg = format!("Picked up from peg {}. Where to?", p + 1);
                }
            }
            Some(from) => {
                self.held = None;
                if from == p {
                    self.msg = "Put it back.".into();
                    return;
                }
                match oracle::hanoi_apply(&mut self.pegs, (from, p)) {
                    Ok(()) => {
                        self.player_moves += 1;
                        self.msg.clear();
                        if self.pegs[2].len() == self.n as usize {
                            let opt = (1usize << self.n) - 1;
                            self.msg = if self.player_moves == opt {
                                format!("★ Perfect! {} moves, the optimum. ★", self.player_moves)
                            } else {
                                format!("Solved in {} moves (optimal is {opt}). Press r to try again.", self.player_moves)
                            };
                        }
                    }
                    Err(e) => self.msg = format!("Illegal: {e}"),
                }
            }
        }
    }
}

impl Viz for HanoiViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        if self.play_mode {
            vec![("1 2 3", "pick up / drop"), ("r", "restart"), ("+/-", "discs"), ("p", "watch your code")]
        } else {
            vec![("Space", "play/pause"), ("s", "step"), ("r", "reset"), ("+/-", "discs"), ("[ ]", "speed"), ("p", "play yourself")]
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.n = (self.n + 1).min(10);
                self.reset();
            }
            KeyCode::Char('-') => {
                self.n = self.n.saturating_sub(1).max(1);
                self.reset();
            }
            KeyCode::Char('r') => self.reset(),
            KeyCode::Char('p') => {
                self.play_mode = !self.play_mode;
                self.reset();
            }
            KeyCode::Char(c @ '1'..='3') if self.play_mode => self.press_peg(c as usize - '1' as usize),
            KeyCode::Char(' ') if !self.play_mode => {
                if matches!(&self.moves, Outcome::Ok(m) if self.step >= m.len()) || self.error.is_some() {
                    self.reset();
                } else {
                    self.playing = !self.playing;
                }
            }
            KeyCode::Char('s') if !self.play_mode => {
                self.playing = false;
                self.advance();
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.playing && !self.play_mode {
            for _ in 0..self.speed.steps() {
                self.advance();
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [info_area, tower_area] = Layout::vertical([Constraint::Length(5), Constraint::Min(5)]).areas(area);
        let optimal = (1usize << self.n) - 1;
        let mut lines = Vec::new();
        if self.play_mode {
            lines.push(Line::from(format!(
                "YOU play: {} discs · moves {} · optimal {optimal}",
                self.n, self.player_moves
            )));
            lines.push(Line::from("Get every disc onto peg 3. Never put a bigger disc on a smaller one.").fg(Color::DarkGray));
            lines.push(Line::from(self.msg.clone()).fg(Color::Yellow));
        } else {
            match &self.moves {
                Outcome::Ok(m) => {
                    lines.push(Line::from(format!(
                        "Your hanoi({}, 0, 2, 1): move {}/{} · optimal {optimal} · speed {}",
                        self.n,
                        self.step,
                        m.len(),
                        self.speed.label()
                    )));
                    if let Some(e) = &self.error {
                        lines.push(Line::from(format!("✘ {e}")).fg(Color::Red).bold());
                    } else if self.step == m.len() {
                        let solved = self.pegs[2].len() == self.n as usize;
                        lines.push(if solved && m.len() == optimal {
                            Line::from(vec![Span::raw(format!("Solved in {} moves, optimal!", m.len())), ui::verdict(true)])
                        } else if solved {
                            Line::from(format!("Solved, but in {} moves (optimal is {optimal})", m.len())).fg(Color::Yellow)
                        } else {
                            Line::from("✘ Out of moves, but the discs aren't all on peg 3").fg(Color::Red)
                        });
                    } else if let Some(&(a, b)) = m.get(self.step) {
                        lines.push(Line::from(format!("next: peg {} → peg {}", a + 1, b + 1)).fg(Color::DarkGray));
                    }
                }
                other => {
                    f.render_widget(ui::panel("Tower of Hanoi"), area);
                    return ui::issue_box(f, area, &ui::issue(other, "hanoi").unwrap());
                }
            }
        }
        f.render_widget(Paragraph::new(lines).block(ui::panel("Tower of Hanoi")), info_area);

        let block = ui::panel("Pegs");
        let inner = block.inner(tower_area);
        f.render_widget(block, tower_area);
        let colw = (inner.width / 3) as usize;
        let height = self.n as usize + 2;
        let pad_top = (inner.height as usize).saturating_sub(height + 2) / 2;
        let max_half = (colw / 2).saturating_sub(1).max(1);
        let half = |d: u32| -> usize { 1 + (d as usize - 1) * (max_half - 1) / (self.n.max(2) as usize - 1) };
        let mut lines = vec![Line::from(""); pad_top];
        for level in (0..height).rev() {
            let mut spans = Vec::new();
            for (pi, peg) in self.pegs.iter().enumerate() {
                let lifted = self.held == Some(pi) && level + 1 == peg.len();
                match peg.get(level) {
                    Some(&d) => {
                        let h = half(d).min(max_half);
                        let w = 2 * h + 1;
                        let side = colw.saturating_sub(w) / 2;
                        let mut style = Style::new().fg(COLORS[(d as usize - 1) % COLORS.len()]);
                        if lifted {
                            style = style.add_modifier(Modifier::SLOW_BLINK | Modifier::BOLD);
                        }
                        spans.push(Span::raw(" ".repeat(side)));
                        spans.push(Span::styled("█".repeat(w), style));
                        spans.push(Span::raw(" ".repeat(colw.saturating_sub(side + w))));
                    }
                    None => {
                        let side = colw.saturating_sub(1) / 2;
                        spans.push(Span::raw(" ".repeat(side)));
                        spans.push(Span::styled("│", Style::new().fg(Color::Indexed(244))));
                        spans.push(Span::raw(" ".repeat(colw.saturating_sub(side + 1))));
                    }
                }
            }
            lines.push(Line::from(spans));
        }
        lines.push(Line::from("▀".repeat(colw * 3)).fg(Color::Indexed(244)));
        let mut labels = Vec::new();
        for p in 0..3 {
            let style = if self.held == Some(p) {
                Style::new().fg(Color::Black).bg(Color::Yellow).bold()
            } else {
                Style::new().fg(Color::Gray)
            };
            labels.push(Span::styled(format!("{:^colw$}", format!("peg {}", p + 1)), style));
        }
        lines.push(Line::from(labels));
        f.render_widget(Paragraph::new(lines), inner);
    }
}
