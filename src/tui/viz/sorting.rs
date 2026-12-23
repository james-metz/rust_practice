use practice::guard::Outcome;
use practice::problems::sorting::{bubble_sort, insertion_sort, quick_sort, selection_sort};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Rng, Speed};

type SortFn = fn(&mut [i32], &mut Vec<Vec<i32>>);
const ALGS: [(&str, SortFn); 4] = [
    ("Bubble", bubble_sort),
    ("Insertion", insertion_sort),
    ("Selection", selection_sort),
    ("Quick", quick_sort),
];
const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

struct Run {
    result: Vec<i32>,
    frames: Vec<Vec<i32>>,
}

pub struct SortViz {
    rng: Rng,
    data: Vec<i32>,
    size: usize,
    alg: usize,
    runs: Vec<Outcome<Run>>,
    frame: usize,
    playing: bool,
    speed: Speed,
}

impl SortViz {
    pub fn new() -> Self {
        let mut v = SortViz {
            rng: Rng::new(),
            data: vec![],
            size: 32,
            alg: 0,
            runs: vec![],
            frame: 0,
            playing: true,
            speed: Speed::new(0),
        };
        v.shuffle();
        v
    }

    fn shuffle(&mut self) {
        self.data = (1..=self.size as i32).collect();
        self.rng.shuffle(&mut self.data);
        self.runs = ALGS
            .iter()
            .map(|&(_, f)| {
                let d = self.data.clone();
                ui::call(move || {
                    let mut v = d;
                    let mut frames = Vec::new();
                    f(&mut v, &mut frames);
                    frames.truncate(200_000);
                    Run { result: v, frames }
                })
            })
            .collect();
        self.frame = 0;
        self.playing = true;
    }

    fn frames_len(&self) -> usize {
        match &self.runs[self.alg] {
            Outcome::Ok(r) => r.frames.len(),
            _ => 0,
        }
    }
}

impl Viz for SortViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("1-4", "algorithm"), ("Space", "play/pause"), ("s", "step"), ("n", "shuffle"), ("+/-", "size"), ("[ ]", "speed")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        let len = self.frames_len();
        match key.code {
            KeyCode::Char(c @ '1'..='4') => {
                self.alg = c as usize - '1' as usize;
                self.frame = 0;
                self.playing = true;
            }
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
            KeyCode::Char('n') | KeyCode::Char('r') => self.shuffle(),
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.size = (self.size + 8).min(120);
                self.shuffle();
            }
            KeyCode::Char('-') => {
                self.size = self.size.saturating_sub(8).max(8);
                self.shuffle();
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.playing {
            let len = self.frames_len();
            self.frame = (self.frame + self.speed.steps()).min(len);
            if self.frame >= len {
                self.playing = false;
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [top, chart] = Layout::vertical([Constraint::Length(7), Constraint::Min(5)]).areas(area);
        let mut sorted = self.data.clone();
        sorted.sort();

        // leaderboard
        let mut lines = vec![];
        let mut best: Option<usize> = None;
        for r in self.runs.iter().flat_map(|r| r.as_ref().ok()) {
            if r.result == sorted {
                best = Some(best.map_or(r.frames.len(), |b| b.min(r.frames.len())));
            }
        }
        for (i, ((name, _), run)) in ALGS.iter().zip(&self.runs).enumerate() {
            let sel = i == self.alg;
            let mut spans = vec![Span::styled(
                format!("{} {} {:<10}", if sel { "▶" } else { " " }, i + 1, name),
                if sel { Style::new().fg(Color::Yellow).bold() } else { Style::new() },
            )];
            match run {
                Outcome::Ok(r) => {
                    let ok = r.result == sorted;
                    spans.push(Span::raw(format!("{:>7} steps", r.frames.len())));
                    spans.push(ui::verdict(ok));
                    if ok && Some(r.frames.len()) == best {
                        spans.push(Span::styled("  ★ fewest", Style::new().fg(Color::Yellow)));
                    }
                    if !ok {
                        spans.push(Span::styled("  result isn't sorted", Style::new().fg(Color::Red)));
                    }
                }
                other => spans.push(Span::styled(ui::issue(other, name).unwrap(), Style::new().fg(Color::DarkGray))),
            }
            lines.push(Line::from(spans));
        }
        lines.push(Line::from(format!("{} items · speed {}", self.size, self.speed.label())).fg(Color::DarkGray));
        f.render_widget(Paragraph::new(lines).block(ui::panel("Sorting race (steps = frames you recorded)")), top);

        // bars
        let (name, _) = ALGS[self.alg];
        let block = ui::panel(&format!("{name} sort · frame {}/{}", self.frame, self.frames_len()));
        let inner = block.inner(chart);
        f.render_widget(block, chart);
        let Outcome::Ok(run) = &self.runs[self.alg] else {
            return ui::issue_box(f, inner, &ui::issue(&self.runs[self.alg], &format!("{}_sort", name.to_lowercase())).unwrap());
        };
        let (cur, prev): (&[i32], Option<&[i32]>) = if self.frame == 0 {
            (&self.data, None)
        } else {
            let c = &run.frames[self.frame - 1];
            let p = if self.frame >= 2 { &run.frames[self.frame - 2][..] } else { &self.data[..] };
            (c, Some(p))
        };
        let done = self.frame == run.frames.len() && cur == sorted.as_slice();
        let n = cur.len().max(1);
        let bw = ((inner.width as usize) / n).max(1);
        let gap = if bw >= 3 { 1 } else { 0 };
        let h = inner.height as usize;
        let max = *sorted.last().unwrap_or(&1) as f64;
        let mut lines = Vec::new();
        for row in 0..h {
            let level = (h - row) as f64; // 1..=h from the bottom
            let mut spans = Vec::new();
            for (i, &v) in cur.iter().enumerate() {
                let height = v.max(0) as f64 / max * h as f64;
                let ch = if height >= level {
                    '█'
                } else if height > level - 1.0 {
                    BARS[(((height - (level - 1.0)) * 8.0) as usize).min(7)]
                } else {
                    ' '
                };
                let changed = prev.is_some_and(|p| p.get(i) != Some(&v));
                let color = if done {
                    Color::Green
                } else if changed {
                    Color::Red
                } else {
                    Color::Cyan
                };
                spans.push(Span::styled(ch.to_string().repeat(bw - gap), Style::new().fg(color)));
                if gap > 0 {
                    spans.push(Span::raw(" "));
                }
            }
            lines.push(Line::from(spans));
        }
        f.render_widget(Paragraph::new(lines), inner);
        if run.frames.is_empty() && self.data != sorted {
            ui::issue_box(f, inner, "No frames recorded. Push arr.to_vec() after every swap so the race can be animated.");
        }
    }
}
