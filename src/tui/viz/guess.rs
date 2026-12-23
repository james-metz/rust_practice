use practice::guard::Outcome;
use practice::problems::guess_the_number::{bot_play, check_guess, Hint};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui::{self, Rng, Speed};

const MAX: u32 = 100;

#[derive(PartialEq)]
enum Mode {
    Play,
    Bot,
}

pub struct GuessViz {
    rng: Rng,
    mode: Mode,
    secret: u32,
    input: String,
    /// (guess, hint from YOUR check_guess)
    history: Vec<(u32, Hint)>,
    msg: Line<'static>,
    won: bool,
    bot: Outcome<Vec<u32>>,
    bot_step: usize,
    speed: Speed,
    best: Option<usize>,
}

impl GuessViz {
    pub fn new() -> Self {
        let mut v = GuessViz {
            rng: Rng::new(),
            mode: Mode::Play,
            secret: 0,
            input: String::new(),
            history: vec![],
            msg: Line::from(""),
            won: false,
            bot: Outcome::Todo,
            bot_step: 0,
            speed: Speed::new(-4),
            best: None,
        };
        v.new_game();
        v
    }

    fn new_game(&mut self) {
        self.secret = 1 + self.rng.below(MAX as usize) as u32;
        self.input.clear();
        self.history.clear();
        self.won = false;
        self.msg = Line::from("I'm thinking of a number from 1 to 100. Type a guess and press Enter.");
        if self.mode == Mode::Bot {
            let s = self.secret;
            self.bot = ui::call(move || {
                let mut g = bot_play(s, 1, MAX);
                g.truncate(500);
                g
            });
            self.bot_step = 0;
        }
    }

    fn submit(&mut self) {
        let Ok(g) = self.input.trim().parse::<u32>() else {
            self.msg = Line::from("Type a number first.").fg(Color::Yellow);
            return;
        };
        self.input.clear();
        if !(1..=MAX).contains(&g) {
            self.msg = Line::from("Between 1 and 100, please!").fg(Color::Yellow);
            return;
        }
        let s = self.secret;
        let truth = match g.cmp(&s) {
            std::cmp::Ordering::Less => Hint::TooLow,
            std::cmp::Ordering::Greater => Hint::TooHigh,
            std::cmp::Ordering::Equal => Hint::Correct,
        };
        match ui::call(move || check_guess(g, s)) {
            Outcome::Ok(h) => {
                self.history.push((g, h));
                let mut spans = vec![match h {
                    Hint::TooLow => Span::styled(format!("{g} is too low ↑"), Style::new().fg(Color::Cyan).bold()),
                    Hint::TooHigh => Span::styled(format!("{g} is too high ↓"), Style::new().fg(Color::LightRed).bold()),
                    Hint::Correct => {
                        Span::styled(format!("{g} is CORRECT! ★"), Style::new().fg(Color::Yellow).bold())
                    }
                }];
                if h != truth {
                    spans.push(Span::styled(
                        format!("   ⚠ your check_guess is wrong here: it should have said {truth:?}"),
                        Style::new().fg(Color::Red),
                    ));
                }
                if h == Hint::Correct {
                    self.won = true;
                    let n = self.history.len();
                    self.best = Some(self.best.map_or(n, |b| b.min(n)));
                    spans.push(Span::raw(format!("   {n} guesses. Press n for a new game.")));
                }
                self.msg = Line::from(spans);
            }
            other => self.msg = Line::from(ui::issue(&other, "check_guess").unwrap()).fg(Color::Yellow),
        }
    }

    /// Range still possible, given the guesses so far and the TRUE secret.
    fn range(guesses: &[u32], secret: u32) -> (u32, u32) {
        let (mut lo, mut hi) = (1, MAX);
        for &g in guesses {
            if g < secret {
                lo = lo.max(g + 1);
            } else if g > secret {
                hi = hi.min(g.saturating_sub(1));
            }
        }
        (lo, hi)
    }

    fn number_line(&self, guesses: &[u32], width: u16) -> Vec<Line<'static>> {
        let (lo, hi) = Self::range(guesses, self.secret);
        let w = width.max(10) as u32;
        let to_n = |x: u32| 1 + x * MAX / w;
        let mut marks = Vec::new();
        let mut bar = Vec::new();
        for x in 0..w {
            let n = to_n(x);
            let next = to_n(x + 1);
            let hit = guesses.iter().rev().find(|&&g| g >= n && g < next.max(n + 1));
            marks.push(match hit {
                Some(&g) if g == self.secret => Span::styled("★", Style::new().fg(Color::Yellow).bold()),
                Some(_) => Span::styled("▼", Style::new().fg(Color::White)),
                None => Span::raw(" "),
            });
            bar.push(if n >= lo && n <= hi {
                Span::styled("█", Style::new().fg(Color::Green))
            } else {
                Span::styled("░", Style::new().fg(Color::Indexed(238)))
            });
        }
        let mut labels = String::new();
        for x in 0..w {
            let n = to_n(x);
            let s = if x == 0 { "1".to_string() } else if n % 25 == 0 && to_n(x - 1) % 25 != 0 { n.to_string() } else { String::new() };
            if s.is_empty() {
                if labels.chars().count() <= x as usize {
                    labels.push(' ');
                }
            } else {
                labels.push_str(&s);
            }
        }
        vec![
            Line::from(marks),
            Line::from(bar),
            Line::from(labels).fg(Color::DarkGray),
            Line::from(format!("still possible: {lo}..={hi}  ({} numbers)", hi.saturating_sub(lo) + 1)).fg(Color::Green),
        ]
    }
}

impl Viz for GuessViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        match self.mode {
            Mode::Play => vec![("0-9 Enter", "guess"), ("n", "new game"), ("b", "watch your bot")],
            Mode::Bot => vec![("Space", "next game"), ("n", "new secret"), ("[ ]", "speed"), ("b", "play yourself")],
        }
    }

    fn on_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('b') => {
                self.mode = if self.mode == Mode::Play { Mode::Bot } else { Mode::Play };
                self.new_game();
            }
            KeyCode::Char('n') => self.new_game(),
            KeyCode::Char('[') => self.speed.slower(),
            KeyCode::Char(']') => self.speed.faster(),
            KeyCode::Char(' ') if self.mode == Mode::Bot => self.new_game(),
            KeyCode::Char(c) if c.is_ascii_digit() && self.mode == Mode::Play && !self.won => {
                if self.input.len() < 3 {
                    self.input.push(c)
                }
            }
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter if self.mode == Mode::Play && !self.won => self.submit(),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if let (Mode::Bot, Outcome::Ok(g)) = (&self.mode, &self.bot) {
            if self.bot_step < g.len() && self.speed.steps() > 0 {
                self.bot_step += 1;
            }
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [top, line_area, hist_area] =
            Layout::vertical([Constraint::Length(5), Constraint::Length(6), Constraint::Min(3)]).areas(area);
        let line_inner_w = line_area.width.saturating_sub(4);
        match self.mode {
            Mode::Play => {
                let lines = vec![
                    self.msg.clone(),
                    Line::from(""),
                    Line::from(vec![
                        Span::raw("Your guess: "),
                        Span::styled(format!("{}▏", self.input), Style::new().fg(Color::Yellow).bold()),
                        Span::styled(
                            self.best.map(|b| format!("      best: {b} guesses (your bot needs ≤ 7)")).unwrap_or_default(),
                            Style::new().fg(Color::DarkGray),
                        ),
                    ]),
                ];
                f.render_widget(Paragraph::new(lines).block(ui::panel("You vs. the number")), top);
                let guesses: Vec<u32> = self.history.iter().map(|h| h.0).collect();
                f.render_widget(
                    Paragraph::new(self.number_line(&guesses, line_inner_w)).block(ui::panel("Number line")),
                    line_area,
                );
                let items: Vec<Line> = self
                    .history
                    .iter()
                    .enumerate()
                    .rev()
                    .map(|(i, (g, h))| {
                        let (t, c) = match h {
                            Hint::TooLow => ("too low  ↑", Color::Cyan),
                            Hint::TooHigh => ("too high ↓", Color::LightRed),
                            Hint::Correct => ("correct  ★", Color::Yellow),
                        };
                        Line::from(vec![Span::raw(format!("#{:<3} {g:>3}  ", i + 1)), Span::styled(t, Style::new().fg(c))])
                    })
                    .collect();
                f.render_widget(Paragraph::new(items).block(ui::panel("History (from your check_guess)")), hist_area);
            }
            Mode::Bot => {
                let Outcome::Ok(guesses) = &self.bot else {
                    f.render_widget(ui::panel("Bot"), area);
                    return ui::issue_box(f, area, &ui::issue(&self.bot, "bot_play").unwrap());
                };
                let shown = &guesses[..self.bot_step];
                let done = self.bot_step == guesses.len();
                let mut lines = vec![Line::from(vec![
                    Span::raw("Secret: "),
                    Span::styled(self.secret.to_string(), Style::new().fg(Color::Yellow).bold()),
                    Span::raw(format!("   guesses so far: {}   speed {}", shown.len(), self.speed.label())),
                ])];
                if done {
                    let ok = guesses.last() == Some(&self.secret) && guesses.len() <= 7;
                    lines.push(Line::from(vec![
                        Span::raw(format!(
                            "Bot finished in {} guesses (should be ≤ 7, ending on the secret)",
                            guesses.len()
                        )),
                        ui::verdict(ok),
                    ]));
                    lines.push(Line::from("Press Space for another round.").fg(Color::DarkGray));
                }
                f.render_widget(Paragraph::new(lines).block(ui::panel("Your bot is playing")), top);
                f.render_widget(
                    Paragraph::new(self.number_line(shown, line_inner_w)).block(ui::panel("Number line")),
                    line_area,
                );
                let (mut lo, mut hi) = (1u32, MAX);
                let mut items = Vec::new();
                for (i, &g) in shown.iter().enumerate() {
                    let legal = g >= lo && g <= hi;
                    let (t, c) = match g.cmp(&self.secret) {
                        std::cmp::Ordering::Less => ("too low  ↑", Color::Cyan),
                        std::cmp::Ordering::Greater => ("too high ↓", Color::LightRed),
                        std::cmp::Ordering::Equal => ("correct  ★", Color::Yellow),
                    };
                    let mut spans = vec![
                        Span::raw(format!("#{:<3} {g:>3}  ", i + 1)),
                        Span::styled(t, Style::new().fg(c)),
                        Span::styled(format!("   range was {lo}..={hi}"), Style::new().fg(Color::DarkGray)),
                    ];
                    if !legal {
                        spans.push(Span::styled("  ⚠ wasted guess: outside the possible range", Style::new().fg(Color::Red)));
                    }
                    items.push(Line::from(spans));
                    if g < self.secret {
                        lo = lo.max(g + 1)
                    } else if g > self.secret {
                        hi = hi.min(g.saturating_sub(1))
                    }
                }
                f.render_widget(Paragraph::new(items).block(ui::panel("Bot's guesses")), hist_area);
            }
        }
    }
}
