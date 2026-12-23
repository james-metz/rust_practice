use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::prime_and_factorial::{factorial, is_prime, prime_factors, sieve};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui;

const LIMIT: usize = 30_000;

pub struct PrimeViz {
    /// Your is_prime for 0..=LIMIT
    flags: Outcome<Vec<bool>>,
    sieve: Outcome<Vec<bool>>,
    truth: Vec<bool>,
    cursor: usize,
    cols: usize,
    top_row: usize,
    ulam: bool,
    detail: (usize, Outcome<bool>, Outcome<Vec<u64>>, Outcome<Option<u128>>),
}

impl PrimeViz {
    pub fn new() -> Self {
        let flags = ui::call(|| (0..=LIMIT as u64).map(is_prime).collect::<Vec<_>>());
        let sieve = ui::call(|| sieve(LIMIT)).map(|ps| {
            let mut v = vec![false; LIMIT + 1];
            for p in ps.into_iter().filter(|&p| p <= LIMIT) {
                v[p] = true;
            }
            v
        });
        let mut v = PrimeViz {
            flags,
            sieve,
            truth: (0..=LIMIT as u64).map(oracle::is_prime).collect(),
            cursor: 12,
            cols: 10,
            top_row: 0,
            ulam: false,
            detail: (0, Outcome::Todo, Outcome::Todo, Outcome::Todo),
        };
        v.refresh_detail();
        v
    }

    fn refresh_detail(&mut self) {
        let n = self.cursor;
        if self.detail.0 == n {
            return;
        }
        self.detail = (
            n,
            ui::call(move || is_prime(n as u64)),
            ui::call(move || prime_factors(n as u64)),
            ui::call(move || factorial(n as u32)),
        );
    }

    fn move_cursor(&mut self, delta: i64) {
        self.cursor = (self.cursor as i64 + delta).clamp(1, LIMIT as i64) as usize;
        self.refresh_detail();
    }

    fn mistakes(o: &Outcome<Vec<bool>>, truth: &[bool]) -> Option<(usize, Option<usize>)> {
        o.as_ref().ok().map(|v| {
            let bad: Vec<usize> = (0..v.len()).filter(|&i| v[i] != truth[i]).collect();
            (bad.len(), bad.first().copied())
        })
    }

    fn render_details(&self, f: &mut Frame, area: Rect) {
        let n = self.cursor;
        let (_, p, fac, fact) = &self.detail;
        let mut lines = vec![Line::from(vec![Span::raw("n = "), Span::styled(n.to_string(), Style::new().fg(Color::Yellow).bold())]), Line::from("")];
        match p {
            Outcome::Ok(v) => lines.push(Line::from(vec![Span::raw(format!("is_prime → {v}")), ui::verdict(*v == self.truth[n])])),
            o => lines.push(Line::from(ui::issue(o, "is_prime").unwrap()).fg(Color::Yellow)),
        }
        match fac {
            Outcome::Ok(v) => {
                let ok = v.iter().product::<u64>() == n as u64 && v.iter().all(|&x| oracle::is_prime(x)) && v.windows(2).all(|w| w[0] <= w[1]);
                let s = if v.is_empty() { "(none)".to_string() } else { v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" × ") };
                lines.push(Line::from(vec![Span::raw("prime_factors →")]));
                lines.push(Line::from(vec![Span::raw(format!("  {s}")), ui::verdict(ok)]));
            }
            o => lines.push(Line::from(ui::issue(o, "prime_factors").unwrap()).fg(Color::Yellow)),
        }
        match fact {
            Outcome::Ok(v) => {
                let ok = *v == oracle::factorial(n as u32);
                lines.push(Line::from(format!("factorial({n}) →")));
                lines.push(Line::from(vec![
                    Span::raw(format!("  {}", v.map_or("None (overflow)".into(), |x| x.to_string()))),
                    ui::verdict(ok),
                ]));
            }
            o => lines.push(Line::from(ui::issue(o, "factorial").unwrap()).fg(Color::Yellow)),
        }
        lines.push(Line::from(""));
        for (name, o) in [("is_prime", &self.flags), ("sieve", &self.sieve)] {
            match Self::mistakes(o, &self.truth) {
                Some((0, _)) => lines.push(Line::from(vec![Span::raw(format!("{name}: all of 0..={LIMIT} right")), ui::verdict(true)])),
                Some((k, first)) => lines.push(
                    Line::from(format!("{name}: {k} wrong in 0..={LIMIT} (first: {})", first.unwrap_or(0))).fg(Color::Red),
                ),
                None => lines.push(Line::from(ui::issue(o, name).unwrap()).fg(Color::Yellow)),
            }
        }
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).block(ui::panel("Details")), area);
    }

    fn render_grid(&mut self, f: &mut Frame, area: Rect) {
        let block = ui::panel("Numbers   (green = your is_prime says prime · red = wrong · magenta = sieve disagrees)");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let cw = 6usize;
        self.cols = (inner.width as usize / cw).max(1);
        let rows = inner.height as usize;
        let cur_row = (self.cursor - 1) / self.cols;
        if cur_row < self.top_row {
            self.top_row = cur_row;
        } else if cur_row >= self.top_row + rows {
            self.top_row = cur_row + 1 - rows;
        }
        let flags = self.flags.as_ref().ok();
        let sieve = self.sieve.as_ref().ok();
        let mut lines = Vec::new();
        for r in self.top_row..self.top_row + rows {
            let mut spans = Vec::new();
            for c in 0..self.cols {
                let n = r * self.cols + c + 1;
                if n > LIMIT {
                    break;
                }
                let says = flags.map(|v| v[n]);
                let mut style = match says {
                    Some(true) => Style::new().fg(Color::Green).bold(),
                    Some(false) => Style::new().fg(Color::Indexed(240)),
                    None => Style::new().fg(Color::Indexed(236)),
                };
                if says.is_some_and(|s| s != self.truth[n]) {
                    style = Style::new().fg(Color::White).bg(Color::Red).bold();
                } else if sieve.is_some_and(|s| s[n] != self.truth[n]) {
                    style = style.fg(Color::Magenta).underlined();
                }
                if n == self.cursor {
                    style = style.reversed();
                }
                spans.push(Span::styled(format!("{n:>5}"), style));
                spans.push(Span::raw(" "));
            }
            lines.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(lines), inner);
    }

    fn render_ulam(&self, f: &mut Frame, area: Rect) {
        let block = ui::panel("Ulam spiral   (1 in the middle, spiralling out · ● = your is_prime says prime)");
        let inner = block.inner(area);
        f.render_widget(block, area);
        let Some(flags) = self.flags.as_ref().ok() else {
            return ui::issue_box(f, inner, &ui::issue(&self.flags, "is_prime").unwrap());
        };
        let w = (inner.width / 2) as i64; // two terminal columns per cell for a square-ish look
        let h = inner.height as i64;
        let mut grid = vec![vec![Span::raw("  "); w as usize]; h as usize];
        let (mut x, mut y) = (w / 2, h / 2);
        let dirs = [(1, 0), (0, -1), (-1, 0), (0, 1)];
        let (mut d, mut run, mut n) = (0usize, 1i64, 1usize);
        let max_n = ((w.max(h) + 2) * (w.max(h) + 2)) as usize;
        'outer: loop {
            for _ in 0..2 {
                for _ in 0..run {
                    if n > LIMIT || n > max_n {
                        break 'outer;
                    }
                    if x >= 0 && y >= 0 && x < w && y < h {
                        let says = flags[n];
                        let wrong = says != self.truth[n];
                        grid[y as usize][x as usize] = if wrong {
                            Span::styled("✘ ", Style::new().fg(Color::Red).bold())
                        } else if n == 1 {
                            Span::styled("◆ ", Style::new().fg(Color::Yellow))
                        } else if says {
                            Span::styled("● ", Style::new().fg(Color::Green))
                        } else {
                            Span::styled("· ", Style::new().fg(Color::Indexed(236)))
                        };
                    }
                    x += dirs[d].0;
                    y += dirs[d].1;
                    n += 1;
                }
                d = (d + 1) % 4;
            }
            run += 1;
        }
        f.render_widget(Paragraph::new(grid.into_iter().map(Line::from).collect::<Vec<_>>()), inner);
    }
}

impl Viz for PrimeViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("arrows", "move"), ("PgUp/PgDn", "page"), ("u", "Ulam spiral"), ("Home", "back to 1")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let cols = self.cols as i64;
        match key.code {
            KeyCode::Left => self.move_cursor(-1),
            KeyCode::Right => self.move_cursor(1),
            KeyCode::Up => self.move_cursor(-cols),
            KeyCode::Down => self.move_cursor(cols),
            KeyCode::PageUp => self.move_cursor(-cols * 10),
            KeyCode::PageDown => self.move_cursor(cols * 10),
            KeyCode::Home => self.move_cursor(-(LIMIT as i64)),
            KeyCode::Char('u') => self.ulam = !self.ulam,
            _ => {}
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [main, side] = Layout::horizontal([Constraint::Min(30), Constraint::Length(40)]).areas(area);
        if self.ulam {
            self.render_ulam(f, main);
        } else {
            self.render_grid(f, main);
            if let Some(msg) = ui::issue(&self.flags, "is_prime") {
                ui::issue_box(f, main, &msg);
            }
        }
        self.render_details(f, side);
    }
}
