use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::knights_tour::{knight_moves, knights_tour};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Speed};

type Pos = (usize, usize);

pub struct KnightsViz {
    n: usize,
    start: Pos,
    tour: Option<Outcome<Option<Vec<Pos>>>>,
    step: usize,
    playing: bool,
    speed: Speed,
    // play-it-yourself mode
    play: bool,
    path: Vec<Pos>,
    options: Outcome<Vec<Pos>>,
    hint: bool,
}

impl KnightsViz {
    pub fn new() -> Self {
        let mut v = KnightsViz {
            n: 6,
            start: (0, 0),
            tour: None,
            step: 0,
            playing: false,
            speed: Speed::new(-2),
            play: false,
            path: vec![],
            options: Outcome::Ok(vec![]),
            hint: false,
        };
        v.reset();
        v
    }

    fn reset(&mut self) {
        self.tour = None;
        self.step = 0;
        self.playing = false;
        self.path = vec![self.start];
        self.refresh_options();
    }

    fn run(&mut self) {
        let (n, s) = (self.n, self.start);
        self.tour = Some(ui::call(move || knights_tour(n, s)));
        self.step = 1;
        self.playing = true;
    }

    fn refresh_options(&mut self) {
        let (n, cur) = (self.n, *self.path.last().unwrap_or(&self.start));
        let visited = self.path.clone();
        self.options = ui::call(move || knight_moves(n, cur)).map(|mut v| {
            v.retain(|p| p.0 < n && p.1 < n && !visited.contains(p));
            v.sort();
            v.dedup();
            v
        });
    }

    /// Validate the first `upto` squares of the tour.
    fn tour_error(&self, path: &[Pos], upto: usize) -> Option<String> {
        let n = self.n;
        if path.first() != Some(&self.start) {
            return Some(format!("tour should start at {:?}", self.start));
        }
        let mut seen = vec![vec![false; n]; n];
        for i in 0..upto.min(path.len()) {
            let p = path[i];
            if p.0 >= n || p.1 >= n {
                return Some(format!("step {} {p:?} is off the board", i + 1));
            }
            if seen[p.0][p.1] {
                return Some(format!("step {} revisits {p:?}", i + 1));
            }
            seen[p.0][p.1] = true;
            if i > 0 && !oracle::is_knight_step(path[i - 1], p) {
                return Some(format!("{:?} → {p:?} isn't a knight move", path[i - 1]));
            }
        }
        None
    }

    fn degree(&self, p: Pos) -> usize {
        oracle::knight_moves(self.n, p).into_iter().filter(|q| !self.path.contains(q)).count()
    }
}

impl Viz for KnightsViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        if self.play {
            vec![("1-8", "jump"), ("u", "undo"), ("h", "Warnsdorff hint"), ("arrows", "start square"), ("+/-", "size"), ("p", "watch your code")]
        } else {
            vec![("Space", "run/pause"), ("arrows", "start square"), ("+/-", "size"), ("[ ]", "speed"), ("p", "play yourself")]
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        let n = self.n;
        let fresh = self.tour.is_none() && self.path.len() <= 1;
        match key.code {
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.n = (n + 1).min(10);
                self.reset();
            }
            KeyCode::Char('-') => {
                self.n = n.saturating_sub(1).max(3);
                self.start = (self.start.0.min(self.n - 1), self.start.1.min(self.n - 1));
                self.reset();
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right if fresh || !self.playing => {
                let (r, c) = self.start;
                self.start = match key.code {
                    KeyCode::Up => (r.saturating_sub(1), c),
                    KeyCode::Down => ((r + 1).min(n - 1), c),
                    KeyCode::Left => (r, c.saturating_sub(1)),
                    _ => (r, (c + 1).min(n - 1)),
                };
                self.reset();
            }
            KeyCode::Char('p') => {
                self.play = !self.play;
                self.reset();
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            KeyCode::Char(' ') if !self.play => match &self.tour {
                None => self.run(),
                Some(Outcome::Ok(Some(t))) if self.step >= t.len() => {
                    self.step = 1;
                    self.playing = true;
                }
                Some(_) => self.playing = !self.playing,
            },
            KeyCode::Char('r') => self.reset(),
            KeyCode::Char('h') if self.play => self.hint = !self.hint,
            KeyCode::Char('u') | KeyCode::Backspace if self.play => {
                if self.path.len() > 1 {
                    self.path.pop();
                    self.refresh_options();
                }
            }
            KeyCode::Char(c @ '1'..='8') if self.play => {
                let i = c as usize - '1' as usize;
                if let Outcome::Ok(opts) = &self.options {
                    if let Some(&p) = opts.get(i) {
                        self.path.push(p);
                        self.refresh_options();
                    }
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self) {
        if !self.playing || self.play {
            return;
        }
        if let Some(Outcome::Ok(Some(t))) = &self.tour {
            let len = t.len();
            let bad = self.tour_error(t, self.step).is_some();
            if bad || self.step >= len {
                self.playing = false;
            } else {
                self.step = (self.step + self.speed.steps()).min(len);
            }
        } else {
            self.playing = false;
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [board_area, side] = Layout::horizontal([Constraint::Min(20), Constraint::Length(44)]).areas(area);
        let n = self.n;
        let total = n * n;

        // what to draw
        let (path, error): (Vec<Pos>, Option<String>) = if self.play {
            (self.path.clone(), None)
        } else {
            match &self.tour {
                Some(Outcome::Ok(Some(t))) => {
                    let shown = self.step.min(t.len());
                    (t[..shown].to_vec(), self.tour_error(t, shown))
                }
                _ => (vec![self.start], None),
            }
        };
        let options: Vec<Pos> = if self.play { self.options.as_ref().ok().cloned().unwrap_or_default() } else { vec![] };

        let block = ui::panel(&format!("{n} × {n} board"));
        let inner = block.inner(board_area);
        f.render_widget(block, board_area);
        let (cw, ch) = if n * 6 <= inner.width as usize && n * 3 <= inner.height as usize {
            (6, 3)
        } else if n * 4 <= inner.width as usize && n * 2 <= inner.height as usize {
            (4, 2)
        } else {
            (3, 1)
        };
        let mut lines = Vec::new();
        for r in 0..n {
            for sub in 0..ch {
                let mut spans = Vec::new();
                for c in 0..n {
                    let light = (r + c) % 2 == 0;
                    let mut bg = if light { Color::Indexed(250) } else { Color::Indexed(243) };
                    let mut fg = Color::Black;
                    let mut text = String::new();
                    let order = path.iter().position(|&p| p == (r, c));
                    if let Some(i) = order {
                        let t = i as f32 / total.max(1) as f32;
                        bg = Color::Indexed(if t < 0.33 { 24 } else if t < 0.66 { 30 } else { 36 });
                        fg = Color::White;
                        text = (i + 1).to_string();
                    }
                    if Some(&(r, c)) == path.last() {
                        bg = Color::Yellow;
                        fg = Color::Black;
                        text = "♞".into();
                    }
                    if let Some(k) = options.iter().position(|&p| p == (r, c)) {
                        bg = Color::Green;
                        fg = Color::Black;
                        text = if self.hint { format!("{}:{}", k + 1, self.degree((r, c))) } else { (k + 1).to_string() };
                    }
                    let t = if sub == ch / 2 { text } else { String::new() };
                    spans.push(Span::styled(format!("{t:^cw$}"), Style::new().bg(bg).fg(fg).bold()));
                }
                lines.push(Line::from(spans));
            }
        }
        f.render_widget(Paragraph::new(lines), ui::centered(inner, (n * cw) as u16, (n * ch) as u16));

        // side panel
        let mut info = vec![Line::from(format!("Start {:?} · visited {}/{total}", self.start, path.len())), Line::from("")];
        if self.play {
            info.push(Line::from("Do the tour yourself! Green squares are the moves your knight_moves allows (minus visited squares)."));
            info.push(Line::from(""));
            match &self.options {
                Outcome::Ok(o) if path.len() == total => {
                    let _ = o;
                    info.push(Line::from("★ You toured the whole board! ★").fg(Color::Yellow).bold());
                }
                Outcome::Ok(o) if o.is_empty() => info.push(Line::from("Stuck! Press u to undo.").fg(Color::Red)),
                Outcome::Ok(_) => {
                    if self.hint {
                        info.push(Line::from("Hint is on: label:N, where N = onward moves from that square. Warnsdorff says pick the smallest N.").fg(Color::Cyan));
                    } else {
                        info.push(Line::from("Press h for a hint.").fg(Color::DarkGray));
                    }
                }
                o => info.push(Line::from(ui::issue(o, "knight_moves").unwrap()).fg(Color::Yellow)),
            }
        } else {
            match &self.tour {
                None => info.push(Line::from("Move the start square with the arrows, then press Space to run your knights_tour.")),
                Some(Outcome::Ok(None)) => {
                    let note = if n == 5 && (self.start.0 + self.start.1) % 2 == 1 {
                        " (correct: on 5x5 there's none from odd squares)"
                    } else if n <= 4 {
                        " (correct: no tours exist on boards this small)"
                    } else {
                        " (but a tour does exist from here!)"
                    };
                    info.push(Line::from(format!("Your knights_tour returned None{note}")));
                }
                Some(Outcome::Ok(Some(t))) => {
                    info.push(Line::from(format!("Step {}/{} · speed {}", self.step.min(t.len()), t.len(), self.speed.label())));
                    if let Some(e) = &error {
                        info.push(Line::from(format!("✘ {e}")).fg(Color::Red).bold());
                    } else if self.step >= t.len() {
                        let ok = t.len() == total;
                        info.push(Line::from(vec![
                            Span::raw(if ok { "Full tour!".to_string() } else { format!("Tour only has {} squares", t.len()) }),
                            ui::verdict(ok),
                        ]));
                    }
                }
                Some(o) => info.push(Line::from(ui::issue(o, "knights_tour").unwrap()).fg(Color::Yellow)),
            }
        }
        f.render_widget(Paragraph::new(info).wrap(Wrap { trim: true }).block(ui::panel("Knight's tour")), side);
    }
}
