//! Small shared helpers for the visualizers.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use practice::guard::{self, Outcome};
use ratatui::prelude::*;
use ratatui::widgets::*;

/// Run user code safely (3 second limit).
pub fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Outcome<T> {
    guard::run(Duration::from_secs(3), f)
}

/// Like `call` but with a short limit, for things run every frame.
pub fn call_quick<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Outcome<T> {
    guard::run(Duration::from_millis(1000), f)
}

/// A friendly explanation of why a call didn't produce a value.
pub fn issue<T>(o: &Outcome<T>, what: &str) -> Option<String> {
    match o {
        Outcome::Ok(_) => None,
        Outcome::Todo => Some(format!("{what} is still todo!(). Implement it, then press R to rebuild.")),
        Outcome::Panic(m) => Some(format!("{what} panicked: {m}")),
        Outcome::Timeout => Some(format!("{what} didn't finish in time. Infinite loop, or just too slow?")),
    }
}

pub fn issue_box(f: &mut Frame, area: Rect, msg: &str) {
    let w = area.width.saturating_sub(4).min(72);
    let h = (msg.len() as u16 / w.max(1) + 4).min(area.height);
    let r = centered(area, w, h);
    f.render_widget(Clear, r);
    f.render_widget(
        Paragraph::new(msg.to_string())
            .wrap(Wrap { trim: true })
            .style(Style::new().fg(Color::Yellow))
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(Style::new().fg(Color::Yellow))
                    .title(" heads up ")
                    .padding(Padding::horizontal(1)),
            ),
        r,
    );
}

pub fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(area.x + (area.width - w) / 2, area.y + (area.height - h) / 2, w, h)
}

pub fn panel(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {title} "))
}

pub fn help_line(keys: &[(&str, &str)]) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (i, (k, v)) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ", Style::new()));
        }
        spans.push(Span::styled(k.to_string(), Style::new().fg(Color::Black).bg(Color::Gray)));
        spans.push(Span::styled(format!(" {v}"), Style::new().fg(Color::Gray)));
    }
    Line::from(spans)
}

/// A ✔ / ✘ verdict span.
pub fn verdict(ok: bool) -> Span<'static> {
    if ok {
        Span::styled(" ✔", Style::new().fg(Color::Green).bold())
    } else {
        Span::styled(" ✘", Style::new().fg(Color::Red).bold())
    }
}

/// Tiny xorshift random number generator (no extra crates needed).
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42);
        Rng(seed | 1)
    }

    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Uniform-ish in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    pub fn chance(&mut self, p: f64) -> bool {
        (self.next() % 10_000) as f64 / 10_000.0 < p
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// Animation speed control. Each tick is ~33ms.
pub struct Speed {
    level: i32,
    acc: u32,
}

impl Speed {
    pub fn new(level: i32) -> Self {
        Speed { level, acc: 0 }
    }
    pub fn faster(&mut self) {
        self.level = (self.level + 1).min(10);
    }
    pub fn slower(&mut self) {
        self.level = (self.level - 1).max(-5);
    }
    /// How many animation steps to advance this tick.
    pub fn steps(&mut self) -> usize {
        if self.level >= 0 {
            1 << self.level
        } else {
            self.acc += 1;
            if self.acc >= 1 << (-self.level) {
                self.acc = 0;
                1
            } else {
                0
            }
        }
    }
    pub fn label(&self) -> String {
        let per_sec = 30.0 * 2f64.powi(self.level);
        if per_sec >= 10.0 {
            format!("{:.0}/s", per_sec)
        } else {
            format!("{:.1}/s", per_sec)
        }
    }
}
