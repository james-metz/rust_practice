use practice::guard::Outcome;
use practice::problems::binary_search::binary_search;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Rng, Speed};

const N: usize = 48;

pub struct SearchViz {
    rng: Rng,
    arr: Vec<i32>,
    target: i32,
    missing: bool,
    run: Outcome<(Option<usize>, Vec<usize>)>,
    step: usize,
    playing: bool,
    speed: Speed,
}

impl SearchViz {
    pub fn new() -> Self {
        let mut v = SearchViz {
            rng: Rng::new(),
            arr: vec![],
            target: 0,
            missing: false,
            run: Outcome::Todo,
            step: 0,
            playing: true,
            speed: Speed::new(-4),
        };
        v.new_puzzle();
        v
    }

    fn new_puzzle(&mut self) {
        let mut x = self.rng.below(10) as i32;
        self.arr = (0..N)
            .map(|_| {
                x += 1 + self.rng.below(4) as i32;
                x
            })
            .collect();
        self.target = if self.missing {
            // a value that falls in a gap (or past the end)
            let gaps: Vec<i32> = self.arr.windows(2).filter(|w| w[1] - w[0] > 1).map(|w| w[0] + 1).collect();
            if gaps.is_empty() { self.arr[N - 1] + 3 } else { gaps[self.rng.below(gaps.len())] }
        } else {
            self.arr[self.rng.below(N)]
        };
        let (a, t) = (self.arr.clone(), self.target);
        self.run = ui::call(move || {
            let mut probes = Vec::new();
            let r = binary_search(&a, t, &mut probes);
            probes.truncate(10_000);
            (r, probes)
        });
        self.step = 0;
        self.playing = true;
    }
}

impl Viz for SearchViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("Space", "play/pause"), ("s", "step"), ("n", "new array"), ("m", "toggle missing target"), ("[ ]", "speed")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let total = match &self.run {
            Outcome::Ok((_, p)) => p.len(),
            _ => 0,
        };
        match key.code {
            KeyCode::Char(' ') => {
                if self.step >= total {
                    self.step = 0;
                }
                self.playing = !self.playing
            }
            KeyCode::Char('s') | KeyCode::Right => {
                self.playing = false;
                self.step = (self.step + 1).min(total);
            }
            KeyCode::Left => {
                self.playing = false;
                self.step = self.step.saturating_sub(1);
            }
            KeyCode::Char('n') => self.new_puzzle(),
            KeyCode::Char('m') => {
                self.missing = !self.missing;
                self.new_puzzle();
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if let (true, Outcome::Ok((_, p))) = (self.playing, &self.run) {
            if self.speed.steps() > 0 {
                if self.step < p.len() {
                    self.step += 1;
                } else {
                    self.playing = false;
                }
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [info_area, arr_area] = Layout::vertical([Constraint::Length(8), Constraint::Min(0)]).areas(area);
        let Outcome::Ok((result, probes)) = &self.run else {
            f.render_widget(ui::panel("Binary search"), area);
            return ui::issue_box(f, area, &ui::issue(&self.run, "binary_search").unwrap());
        };
        let budget = (usize::BITS - N.leading_zeros()) as usize;
        let truth = self.arr.iter().position(|&v| v == self.target);

        // replay probes to find the live window
        let (mut lo, mut hi) = (0usize, N);
        let mut bad_probe = None;
        let mut explain = String::from("Press Space to watch your search, or s to step.");
        for &p in &probes[..self.step] {
            if p >= N {
                bad_probe = Some(p);
                break;
            }
            let v = self.arr[p];
            explain = if v < self.target {
                lo = lo.max(p + 1);
                format!("arr[{p}] = {v} < {}: the target must be to the RIGHT", self.target)
            } else if v > self.target {
                hi = hi.min(p);
                format!("arr[{p}] = {v} > {}: the target must be to the LEFT", self.target)
            } else {
                format!("arr[{p}] = {v}: found it!")
            };
        }
        let current = self.step.checked_sub(1).map(|i| probes[i]);
        let done = self.step == probes.len();

        let mut lines = vec![
            Line::from(vec![
                Span::raw("Looking for "),
                Span::styled(self.target.to_string(), Style::new().fg(Color::Yellow).bold()),
                Span::raw(if self.missing { "  (not in the array, press m to switch)" } else { "" }),
            ]),
            Line::from(format!(
                "Probe {}/{}   speed {}   budget: ⌊log₂ {N}⌋+1 = {budget} probes",
                self.step,
                probes.len(),
                self.speed.label()
            )),
            Line::from(explain).fg(Color::Cyan),
        ];
        if let Some(p) = bad_probe {
            lines.push(Line::from(format!("✘ probe index {p} is out of bounds!")).fg(Color::Red));
        }
        if done {
            let correct = match (result, truth) {
                (Some(i), Some(_)) => self.arr.get(*i) == Some(&self.target),
                (None, None) => true,
                _ => false,
            };
            lines.push(Line::from(vec![
                Span::raw(format!("Your answer: {result:?}   expected: {truth:?}")),
                ui::verdict(correct),
            ]));
            let within = probes.len() <= budget;
            lines.push(Line::from(vec![
                Span::raw(format!(
                    "Probes used: {}   (a linear scan would need {})",
                    probes.len(),
                    truth.map_or(N, |i| i + 1)
                )),
                ui::verdict(within),
            ]));
        }
        f.render_widget(Paragraph::new(lines).block(ui::panel("Binary search")), info_area);

        let block = ui::panel("Sorted array   (yellow = probe · grey = ruled out · green = found)");
        let inner = block.inner(arr_area);
        f.render_widget(block, arr_area);
        let cw = 6usize;
        let per_row = ((inner.width as usize) / cw).max(1);
        let mut lines = Vec::new();
        for chunk_start in (0..N).step_by(per_row) {
            let idx: Vec<usize> = (chunk_start..(chunk_start + per_row).min(N)).collect();
            let mut vals = Vec::new();
            let mut ids = Vec::new();
            for &i in &idx {
                let probed_before = probes[..self.step].contains(&i);
                let mut style = if i < lo || i >= hi {
                    Style::new().fg(Color::Indexed(239))
                } else {
                    Style::new().fg(Color::White)
                };
                if probed_before {
                    style = style.underlined();
                }
                if Some(i) == current {
                    style = if self.arr[i] == self.target {
                        Style::new().fg(Color::Black).bg(Color::Green).bold()
                    } else {
                        Style::new().fg(Color::Black).bg(Color::Yellow).bold()
                    };
                }
                vals.push(Span::styled(format!("{:^cw$}", self.arr[i]), style));
                ids.push(Span::styled(format!("{:^cw$}", format!("[{i}]")), Style::new().fg(Color::Indexed(240))));
            }
            lines.push(Line::from(vals));
            lines.push(Line::from(ids));
            lines.push(Line::from(""));
        }
        f.render_widget(Paragraph::new(lines), inner);
    }
}
