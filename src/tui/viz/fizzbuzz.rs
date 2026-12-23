use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::fizzbuzz::fizzbuzz;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Speed};

pub struct FizzViz {
    results: Outcome<Vec<String>>,
    shown: usize,
    playing: bool,
    speed: Speed,
}

impl FizzViz {
    pub fn new() -> Self {
        FizzViz {
            results: ui::call(|| (1..=100).map(fizzbuzz).collect()),
            shown: 0,
            playing: true,
            speed: Speed::new(-1),
        }
    }
}

fn style_for(expected: &str) -> Style {
    match expected {
        "FizzBuzz" => Style::new().fg(Color::Magenta).bold(),
        "Fizz" => Style::new().fg(Color::Yellow).bold(),
        "Buzz" => Style::new().fg(Color::Cyan).bold(),
        _ => Style::new().fg(Color::DarkGray),
    }
}

impl Viz for FizzViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("Space", "pause"), ("r", "replay"), ("[ ]", "speed")]
    }

    fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(' ') => self.playing = !self.playing,
            KeyCode::Char('r') => {
                self.shown = 0;
                self.playing = true;
            }
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.playing {
            self.shown = (self.shown + self.speed.steps()).min(100);
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [top, grid_area] = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(area);
        let Outcome::Ok(results) = &self.results else {
            f.render_widget(ui::panel("FizzBuzz 1..=100"), area);
            return ui::issue_box(f, area, &ui::issue(&self.results, "fizzbuzz").unwrap());
        };
        let wrong: Vec<u32> = (1..=self.shown as u32)
            .filter(|&n| results[n as usize - 1] != oracle::fizzbuzz(n))
            .collect();
        let mut stats = vec![
            Span::raw(format!(" Revealed {:>3}/100   ", self.shown)),
            Span::styled(format!("✔ {} correct   ", self.shown - wrong.len()), Style::new().fg(Color::Green)),
            Span::styled(format!("✘ {} wrong   ", wrong.len()), Style::new().fg(Color::Red)),
            Span::styled(format!("speed {}", self.speed.label()), Style::new().fg(Color::DarkGray)),
        ];
        if self.shown == 100 && wrong.is_empty() {
            stats.push(Span::styled("   ★ FizzBuzz master! ★", Style::new().fg(Color::Yellow).bold()));
        } else if let Some(&n) = wrong.first() {
            stats.push(Span::styled(
                format!("   first wrong: fizzbuzz({n}) gave {:?}", results[n as usize - 1]),
                Style::new().fg(Color::Red),
            ));
        }
        f.render_widget(Paragraph::new(Line::from(stats)).block(ui::panel("Score")), top);

        let block = ui::panel("FizzBuzz 1..=100   (magenta FizzBuzz · yellow Fizz · cyan Buzz · red = wrong)");
        let inner = block.inner(grid_area);
        f.render_widget(block, grid_area);
        let cw = (inner.width / 10).max(4) as usize;
        let spacing = inner.height >= 20;
        let mut lines = Vec::new();
        for row in 0..10 {
            let mut spans = Vec::new();
            for col in 0..10 {
                let n = row * 10 + col + 1;
                let (text, style) = if n > self.shown {
                    ("·".to_string(), Style::new().fg(Color::Indexed(238)))
                } else {
                    let got = &results[n - 1];
                    let expected = oracle::fizzbuzz(n as u32);
                    if *got == expected {
                        (got.clone(), style_for(&expected))
                    } else {
                        (got.clone(), Style::new().fg(Color::White).bg(Color::Red).bold())
                    }
                };
                let text: String = text.chars().take(cw - 1).collect();
                spans.push(Span::styled(format!("{text:^cw$}"), style));
            }
            lines.push(Line::from(spans));
            if spacing {
                lines.push(Line::from(""));
            }
        }
        f.render_widget(Paragraph::new(lines), inner);
    }
}
