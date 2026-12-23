use std::collections::BTreeMap;

use practice::checks::oracle;
use practice::guard::Outcome;
use practice::problems::palindrome_anagram_check::{is_anagram, is_palindrome, longest_palindromic_substring};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::Viz;
use crate::tui::ui;

const PAL_EXAMPLES: &[&str] = &[
    "A man, a plan, a canal: Panama!",
    "racecar",
    "Was it a car or a cat I saw?",
    "No 'x' in Nixon",
    "hello world",
    "Never odd or even",
    "forgeeksskeegfor",
    "Rust is fun",
    "babad",
];
const ANA_EXAMPLES: &[(&str, &str)] = &[
    ("listen", "silent"),
    ("Dormitory", "Dirty room"),
    ("The eyes", "They see"),
    ("Astronomer", "Moon starer"),
    ("hello", "world"),
    ("aab", "abb"),
    ("Clint Eastwood", "Old West Action"),
];

pub struct PalViz {
    fields: [String; 3],
    active: usize,
    pal_ex: usize,
    ana_ex: usize,
    pal: Outcome<bool>,
    longest: Outcome<String>,
    ana: Outcome<bool>,
}

impl PalViz {
    pub fn new() -> Self {
        let mut v = PalViz {
            fields: [PAL_EXAMPLES[0].into(), ANA_EXAMPLES[0].0.into(), ANA_EXAMPLES[0].1.into()],
            active: 0,
            pal_ex: 0,
            ana_ex: 0,
            pal: Outcome::Todo,
            longest: Outcome::Todo,
            ana: Outcome::Todo,
        };
        v.recompute();
        v
    }

    fn recompute(&mut self) {
        let s = self.fields[0].clone();
        self.pal = ui::call(move || is_palindrome(&s));
        let s = self.fields[0].clone();
        self.longest = ui::call(move || longest_palindromic_substring(&s));
        let (a, b) = (self.fields[1].clone(), self.fields[2].clone());
        self.ana = ui::call(move || is_anagram(&a, &b));
    }

    fn input_line(&self, i: usize, label: &str) -> Line<'static> {
        let active = self.active == i;
        Line::from(vec![
            Span::styled(format!("{label} "), Style::new().fg(if active { Color::Yellow } else { Color::DarkGray })),
            Span::styled(self.fields[i].clone(), Style::new().fg(Color::White).bold()),
            Span::styled(if active { "▏" } else { "" }, Style::new().fg(Color::Yellow)),
        ])
    }

    fn result_line(name: &str, got: &Outcome<bool>, expected: bool) -> Line<'static> {
        match got {
            Outcome::Ok(v) => Line::from(vec![
                Span::raw(format!("{name} → ")),
                Span::styled(v.to_string(), Style::new().bold()),
                ui::verdict(*v == expected),
                Span::styled(
                    if *v == expected { String::new() } else { format!("  (expected {expected})") },
                    Style::new().fg(Color::Red),
                ),
            ]),
            other => Line::from(ui::issue(other, name).unwrap()).fg(Color::Yellow),
        }
    }
}

impl Viz for PalViz {
    fn keys(&self) -> Vec<(&'static str, &'static str)> {
        vec![("type", "edit"), ("↑↓", "field"), ("←→", "examples"), ("Ctrl-U", "clear")]
    }

    fn captures_text(&self) -> bool {
        true
    }

    fn on_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Up => self.active = (self.active + 2) % 3,
            KeyCode::Down | KeyCode::Enter => self.active = (self.active + 1) % 3,
            KeyCode::Left | KeyCode::Right => {
                let forward = key.code == KeyCode::Right;
                if self.active == 0 {
                    let n = PAL_EXAMPLES.len();
                    self.pal_ex = if forward { (self.pal_ex + 1) % n } else { (self.pal_ex + n - 1) % n };
                    self.fields[0] = PAL_EXAMPLES[self.pal_ex].into();
                } else {
                    let n = ANA_EXAMPLES.len();
                    self.ana_ex = if forward { (self.ana_ex + 1) % n } else { (self.ana_ex + n - 1) % n };
                    self.fields[1] = ANA_EXAMPLES[self.ana_ex].0.into();
                    self.fields[2] = ANA_EXAMPLES[self.ana_ex].1.into();
                }
                self.recompute();
            }
            KeyCode::Char('u') if ctrl => {
                self.fields[self.active].clear();
                self.recompute();
            }
            KeyCode::Backspace => {
                self.fields[self.active].pop();
                self.recompute();
            }
            KeyCode::Char(c) if !ctrl => {
                if self.fields[self.active].chars().count() < 80 {
                    self.fields[self.active].push(c);
                    self.recompute();
                }
            }
            _ => {}
        }
    }

    fn render(&mut self, f: &mut Frame, area: Rect) {
        let [pal_area, ana_area] = Layout::vertical([Constraint::Length(12), Constraint::Min(8)]).areas(area);

        // ---- palindrome
        let text = &self.fields[0];
        let norm = oracle::normalize(text);
        let mut lines = vec![
            self.input_line(0, "text ›"),
            Line::from(""),
            Self::result_line("is_palindrome", &self.pal, oracle::is_palindrome(text)),
        ];
        let n = norm.len();
        let fwd: Vec<Span> = norm
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let ok = norm[i] == norm[n - 1 - i];
                Span::styled(format!("{c} "), Style::new().fg(if ok { Color::Green } else { Color::Red }).bold())
            })
            .collect();
        let rev: Vec<Span> = norm
            .iter()
            .rev()
            .enumerate()
            .map(|(i, c)| {
                let ok = norm[i] == norm[n - 1 - i];
                Span::styled(format!("{c} "), Style::new().fg(if ok { Color::Green } else { Color::Red }))
            })
            .collect();
        lines.push(Line::from(vec![Span::styled("cleaned  ", Style::new().fg(Color::DarkGray))].into_iter().chain(fwd).collect::<Vec<_>>()));
        lines.push(Line::from(vec![Span::styled("reversed ", Style::new().fg(Color::DarkGray))].into_iter().chain(rev).collect::<Vec<_>>()));
        lines.push(Line::from(""));
        match &self.longest {
            Outcome::Ok(sub) => {
                let expected = oracle::longest_palindrome(text);
                let mut spans = vec![Span::styled("longest  ", Style::new().fg(Color::DarkGray))];
                if let Some(pos) = text.find(sub.as_str()).filter(|_| !sub.is_empty()) {
                    spans.push(Span::raw(text[..pos].to_string()));
                    spans.push(Span::styled(sub.clone(), Style::new().fg(Color::Black).bg(Color::Magenta).bold()));
                    spans.push(Span::raw(text[pos + sub.len()..].to_string()));
                } else {
                    spans.push(Span::raw(text.clone()));
                }
                lines.push(Line::from(spans));
                lines.push(Line::from(vec![
                    Span::raw(format!("longest_palindromic_substring → {sub:?}")),
                    ui::verdict(*sub == expected),
                    Span::styled(
                        if *sub == expected { String::new() } else { format!("  (expected {expected:?})") },
                        Style::new().fg(Color::Red),
                    ),
                ]));
            }
            other => lines.push(Line::from(ui::issue(other, "longest_palindromic_substring").unwrap()).fg(Color::Yellow)),
        }
        let border = if self.active == 0 { Color::Yellow } else { Color::Reset };
        f.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }).block(
                ui::panel("Palindrome   (green pairs match their mirror, red ones don't)").border_style(Style::new().fg(border)),
            ),
            pal_area,
        );

        // ---- anagram
        let (a, b) = (&self.fields[1], &self.fields[2]);
        let mut counts: BTreeMap<char, (usize, usize)> = BTreeMap::new();
        for c in oracle::normalize(a) {
            counts.entry(c).or_default().0 += 1;
        }
        for c in oracle::normalize(b) {
            counts.entry(c).or_default().1 += 1;
        }
        let mut letters = vec![Span::styled("letter ", Style::new().fg(Color::DarkGray))];
        let mut ca = vec![Span::styled("in A   ", Style::new().fg(Color::DarkGray))];
        let mut cb = vec![Span::styled("in B   ", Style::new().fg(Color::DarkGray))];
        for (ch, (x, y)) in &counts {
            let style = Style::new().fg(if x == y { Color::Green } else { Color::Red });
            letters.push(Span::styled(format!("{ch:>3}"), style.bold()));
            ca.push(Span::styled(format!("{x:>3}"), style));
            cb.push(Span::styled(format!("{y:>3}"), style));
        }
        let lines = vec![
            self.input_line(1, "A ›"),
            self.input_line(2, "B ›"),
            Line::from(""),
            Self::result_line("is_anagram", &self.ana, oracle::is_anagram(a, b)),
            Line::from(""),
            Line::from(letters),
            Line::from(ca),
            Line::from(cb),
        ];
        let border = if self.active > 0 { Color::Yellow } else { Color::Reset };
        f.render_widget(
            Paragraph::new(lines).block(
                ui::panel("Anagram   (letter counts: red = mismatch)").border_style(Style::new().fg(border)),
            ),
            ana_area,
        );
    }
}
