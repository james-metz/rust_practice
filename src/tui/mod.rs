mod ui;
mod viz;

use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use practice::checks::{self, Problem, Status};
use practice::hints;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::prelude::*;
use ratatui::widgets::*;
use ratatui::DefaultTerminal;

pub enum Exit {
    Quit,
    /// Recompile and relaunch, optionally reopening a problem.
    Rebuild(Option<String>),
}

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Menu,
    Problem,
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Play,
    Tests,
    Hints,
}

const TABS: [Tab; 3] = [Tab::Play, Tab::Tests, Tab::Hints];
const SPINNER: [&str; 8] = ["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"];

pub struct App {
    problems: Vec<Problem>,
    results: Vec<Option<Vec<Status>>>,
    rx: mpsc::Receiver<(usize, Vec<Status>)>,
    selected: usize,
    screen: Screen,
    tab: Tab,
    viz: Option<Box<dyn viz::Viz>>,
    /// Hints revealed so far, per problem.
    hints_shown: Vec<usize>,
    scroll: u16,
    frame: u64,
    exit: Option<Exit>,
}

impl App {
    pub fn new(start: Option<String>) -> Self {
        let problems = checks::all();
        let (tx, rx) = mpsc::channel();
        let jobs: Vec<_> = problems.iter().map(|p| p.checks).collect();
        thread::spawn(move || {
            for (i, cs) in jobs.into_iter().enumerate() {
                let r = cs.iter().map(|(_, f)| checks::run_check(*f, Duration::from_secs(5))).collect();
                if tx.send((i, r)).is_err() {
                    return;
                }
            }
        });
        let n = problems.len();
        let mut app = App {
            problems,
            results: vec![None; n],
            rx,
            selected: 0,
            screen: Screen::Menu,
            tab: Tab::Play,
            viz: None,
            hints_shown: vec![0; n],
            scroll: 0,
            frame: 0,
            exit: None,
        };
        if let Some(i) = start.and_then(|id| app.problems.iter().position(|p| p.id == id)) {
            app.selected = i;
            app.open();
        }
        app
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<Exit> {
        let tick = Duration::from_millis(33);
        let mut last_tick = Instant::now();
        loop {
            while let Ok((i, r)) = self.rx.try_recv() {
                self.results[i] = Some(r);
            }
            terminal.draw(|f| self.render(f))?;
            let timeout = tick.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.on_key(key);
                    }
                }
            }
            if last_tick.elapsed() >= tick {
                last_tick = Instant::now();
                self.frame += 1;
                if self.screen == Screen::Problem && self.tab == Tab::Play {
                    if let Some(v) = self.viz.as_mut() {
                        v.tick();
                    }
                }
            }
            if let Some(e) = self.exit.take() {
                return Ok(e);
            }
        }
    }

    fn open(&mut self) {
        self.screen = Screen::Problem;
        self.tab = Tab::Play;
        self.scroll = 0;
        self.viz = Some(viz::make(self.problems[self.selected].id));
    }

    fn on_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Char('c') if ctrl => return self.exit = Some(Exit::Quit),
            KeyCode::Char('r') if ctrl => return self.rebuild(),
            _ => {}
        }
        match self.screen {
            Screen::Menu => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => self.exit = Some(Exit::Quit),
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected = (self.selected + self.problems.len() - 1) % self.problems.len()
                }
                KeyCode::Down | KeyCode::Char('j') => self.selected = (self.selected + 1) % self.problems.len(),
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') => self.open(),
                KeyCode::Char('R') => self.rebuild(),
                _ => {}
            },
            Screen::Problem => {
                let capturing = self.tab == Tab::Play && self.viz.as_ref().is_some_and(|v| v.captures_text());
                match key.code {
                    KeyCode::Esc => {
                        self.screen = Screen::Menu;
                        self.viz = None;
                    }
                    KeyCode::Tab | KeyCode::BackTab => {
                        let i = TABS.iter().position(|t| *t == self.tab).unwrap_or(0);
                        let step = if key.code == KeyCode::Tab { 1 } else { TABS.len() - 1 };
                        self.tab = TABS[(i + step) % TABS.len()];
                        self.scroll = 0;
                    }
                    _ if capturing => self.viz.as_mut().unwrap().on_key(key),
                    KeyCode::Char('q') => self.exit = Some(Exit::Quit),
                    KeyCode::Char('R') => self.rebuild(),
                    _ => match self.tab {
                        Tab::Play => {
                            if let Some(v) = self.viz.as_mut() {
                                v.on_key(key)
                            }
                        }
                        Tab::Tests => self.scroll_keys(key),
                        Tab::Hints => {
                            let total = hints::for_problem(self.problems[self.selected].id).len();
                            let shown = &mut self.hints_shown[self.selected];
                            match key.code {
                                KeyCode::Char('h') | KeyCode::Enter | KeyCode::Char(' ') => {
                                    *shown = (*shown + 1).min(total)
                                }
                                KeyCode::Char('H') | KeyCode::Backspace => *shown = shown.saturating_sub(1),
                                _ => self.scroll_keys(key),
                            }
                        }
                    },
                }
            }
        }
    }

    fn scroll_keys(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
            KeyCode::Home => self.scroll = 0,
            _ => {}
        }
    }

    fn rebuild(&mut self) {
        let id = (self.screen == Screen::Problem).then(|| self.problems[self.selected].id.to_string());
        self.exit = Some(Exit::Rebuild(id));
    }

    // ---------------------------------------------------------------- render

    fn render(&mut self, f: &mut Frame) {
        match self.screen {
            Screen::Menu => self.render_menu(f),
            Screen::Problem => self.render_problem(f),
        }
    }

    fn tally(&self) -> (usize, usize) {
        let total = self.problems.iter().map(|p| p.checks.len()).sum();
        let passed = self
            .results
            .iter()
            .flatten()
            .map(|r| r.iter().filter(|s| **s == Status::Pass).count())
            .sum();
        (passed, total)
    }

    fn badge(&self, i: usize) -> (String, Style) {
        let Some(r) = &self.results[i] else {
            return (SPINNER[(self.frame / 2) as usize % SPINNER.len()].into(), Style::new().fg(Color::Blue));
        };
        let passed = r.iter().filter(|s| **s == Status::Pass).count();
        let todo = r.iter().filter(|s| **s == Status::Todo).count();
        if passed == r.len() {
            ("★".into(), Style::new().fg(Color::Yellow).bold())
        } else if todo == r.len() {
            ("○".into(), Style::new().fg(Color::DarkGray))
        } else if passed > 0 {
            ("◐".into(), Style::new().fg(Color::Cyan))
        } else {
            ("✘".into(), Style::new().fg(Color::Red))
        }
    }

    fn render_menu(&mut self, f: &mut Frame) {
        let [header, body, footer] =
            Layout::vertical([Constraint::Length(5), Constraint::Min(5), Constraint::Length(1)]).areas(f.area());

        // header: title + overall progress
        let (passed, total) = self.tally();
        let stars = (0..self.problems.len())
            .filter(|&i| self.results[i].as_ref().is_some_and(|r| r.iter().all(|s| *s == Status::Pass)))
            .count();
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(Color::Magenta))
            .title(Line::from(" ♛ RUST PRACTICE ARCADE ♞ ").bold().magenta().centered());
        let inner = block.inner(header);
        f.render_widget(block, header);
        let [line1, gauge_area] = Layout::vertical([Constraint::Length(1), Constraint::Length(1)])
            .vertical_margin(1)
            .areas(inner);
        f.render_widget(
            Line::from(vec![
                Span::raw(" Stars "),
                Span::styled(format!("{stars}/{} ", self.problems.len()), Style::new().fg(Color::Yellow).bold()),
                Span::raw("  Checks passed "),
                Span::styled(format!("{passed}/{total}"), Style::new().fg(Color::Green).bold()),
                Span::styled("   (★ = every check passing)", Style::new().fg(Color::DarkGray)),
            ]),
            line1,
        );
        f.render_widget(
            Gauge::default()
                .ratio(if total == 0 { 0.0 } else { passed as f64 / total as f64 })
                .label(format!("{:.0}%", 100.0 * passed as f64 / total.max(1) as f64))
                .gauge_style(Style::new().fg(Color::Green).bg(Color::Black))
                .use_unicode(true),
            gauge_area.inner(Margin::new(1, 0)),
        );

        // problem list
        let [list_area, detail_area] =
            Layout::horizontal([Constraint::Length(42), Constraint::Min(30)]).areas(body);
        let mut items = Vec::new();
        let mut selected_row = 0;
        for (i, p) in self.problems.iter().enumerate() {
            if p.bonus && (i == 0 || !self.problems[i - 1].bonus) {
                items.push(ListItem::new(Line::from(" ─── bonus round ───").fg(Color::Magenta)));
            }
            if i == self.selected {
                selected_row = items.len();
            }
            let (icon, style) = self.badge(i);
            let count = match &self.results[i] {
                Some(r) => format!("{}/{}", r.iter().filter(|s| **s == Status::Pass).count(), r.len()),
                None => "…".into(),
            };
            items.push(ListItem::new(Line::from(vec![
                Span::styled(format!(" {icon} "), style),
                Span::raw(format!("{:<26}", p.title)),
                Span::styled(format!("{count:>6}"), Style::new().fg(Color::DarkGray)),
            ])));
        }
        let list = List::new(items)
            .block(Block::bordered().border_type(BorderType::Rounded).title(" Problems "))
            .highlight_style(Style::new().bg(Color::Indexed(236)).bold())
            .highlight_symbol("▶");
        let mut state = ListState::default().with_selected(Some(selected_row));
        f.render_stateful_widget(list, list_area, &mut state);

        // details
        let p = &self.problems[self.selected];
        let mut lines = vec![
            Line::from(p.summary.to_string()),
            Line::from(""),
            Line::from(vec![Span::raw("Edit: "), Span::styled(p.file, Style::new().fg(Color::Cyan))]),
            Line::from(vec![
                Span::raw("Test: "),
                Span::styled(format!("cargo test {}", p.id), Style::new().fg(Color::Cyan)),
            ]),
            Line::from(""),
        ];
        lines.extend(self.check_lines(self.selected, false));
        f.render_widget(
            Paragraph::new(lines).wrap(Wrap { trim: false }).block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(format!(" {} ", p.title))
                    .padding(Padding::horizontal(1)),
            ),
            detail_area,
        );

        f.render_widget(
            ui::help_line(&[("↑↓", "choose"), ("Enter", "play"), ("R", "rebuild after editing"), ("q", "quit")]),
            footer,
        );
    }

    fn check_lines(&self, i: usize, verbose: bool) -> Vec<Line<'static>> {
        let p = &self.problems[i];
        let Some(results) = &self.results[i] else {
            return vec![Line::from("Running checks…").fg(Color::Blue)];
        };
        let mut lines = Vec::new();
        for ((name, _), status) in p.checks.iter().zip(results) {
            let name = name.replace('_', " ");
            let (icon, color, extra) = match status {
                Status::Pass => ("✔", Color::Green, None),
                Status::Fail(m) => ("✘", Color::Red, Some(m.clone())),
                Status::Todo => ("○", Color::DarkGray, Some("still todo!()".to_string())),
                Status::Panic(m) => ("!", Color::LightRed, Some(format!("panicked: {m}"))),
                Status::Timeout => ("⧗", Color::Magenta, Some("timed out after 5s: infinite loop, or too slow?".to_string())),
            };
            lines.push(Line::from(vec![
                Span::styled(format!("{icon} "), Style::new().fg(color).bold()),
                Span::styled(name, Style::new().fg(color)),
            ]));
            if let Some(extra) = extra {
                if verbose || !matches!(status, Status::Todo) {
                    let text = if verbose { extra } else { extra.lines().next().unwrap_or("").to_string() };
                    for l in text.lines() {
                        lines.push(Line::from(format!("    {l}")).fg(Color::Gray));
                    }
                }
            }
        }
        lines
    }

    fn render_problem(&mut self, f: &mut Frame) {
        let [header, body, footer] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(5), Constraint::Length(1)]).areas(f.area());
        let p = &self.problems[self.selected];
        let (icon, style) = self.badge(self.selected);
        let passed = self.results[self.selected]
            .as_ref()
            .map(|r| format!("{}/{}", r.iter().filter(|s| **s == Status::Pass).count(), r.len()))
            .unwrap_or_else(|| "…".into());
        let hint_total = hints::for_problem(p.id).len();
        let titles = vec![
            Line::from(" Play "),
            Line::from(format!(" Tests {passed} ")),
            Line::from(format!(" Hints {}/{hint_total} ", self.hints_shown[self.selected])),
        ];
        let tab_idx = TABS.iter().position(|t| *t == self.tab).unwrap_or(0);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(Line::from(vec![Span::styled(format!(" {icon} "), style), Span::raw(format!("{} ", p.title)).bold()]))
            .title(Line::from(format!(" {} ", p.file)).right_aligned().fg(Color::DarkGray));
        f.render_widget(
            Tabs::new(titles)
                .select(tab_idx)
                .highlight_style(Style::new().fg(Color::Black).bg(Color::Yellow).bold())
                .divider("│")
                .block(block),
            header,
        );

        let mut keys: Vec<(&str, &str)> = Vec::new();
        match self.tab {
            Tab::Play => {
                if let Some(v) = self.viz.as_mut() {
                    v.render(f, body);
                    keys = v.keys();
                }
            }
            Tab::Tests => {
                let mut lines = vec![
                    Line::from(vec![
                        Span::raw("These are the same checks "),
                        Span::styled(format!("cargo test {}", p.id), Style::new().fg(Color::Cyan)),
                        Span::raw(" runs. Edit the file, then press R to rebuild."),
                    ]),
                    Line::from(""),
                ];
                lines.extend(self.check_lines(self.selected, true));
                f.render_widget(
                    Paragraph::new(lines)
                        .wrap(Wrap { trim: false })
                        .scroll((self.scroll, 0))
                        .block(Block::bordered().border_type(BorderType::Rounded).padding(Padding::horizontal(1))),
                    body,
                );
                keys = vec![("↑↓", "scroll")];
            }
            Tab::Hints => {
                self.render_hints(f, body);
                keys = vec![("h", "reveal next hint"), ("H", "hide one"), ("↑↓", "scroll")];
            }
        }
        let mut all = keys;
        all.extend([("Tab", "switch tab"), ("Esc", "menu"), ("Ctrl-R", "rebuild"), ("Ctrl-C", "quit")]);
        f.render_widget(ui::help_line(&all), footer);
    }

    fn render_hints(&self, f: &mut Frame, area: Rect) {
        let p = &self.problems[self.selected];
        let all = hints::for_problem(p.id);
        let shown = self.hints_shown[self.selected];
        let mut lines = vec![
            Line::from("Stuck? Reveal hints one at a time. They start gentle and end with the whole approach in plain English (no code).")
                .fg(Color::Gray),
            Line::from(""),
        ];
        for (i, h) in all.iter().enumerate() {
            let last = i + 1 == all.len();
            let label = if last { "Full approach".to_string() } else { format!("Hint {}", i + 1) };
            if i < shown {
                lines.push(Line::from(format!("▼ {label}")).fg(if last { Color::Magenta } else { Color::Yellow }).bold());
                lines.push(Line::from(format!("  {h}")));
                lines.push(Line::from(""));
            } else {
                let next = i == shown;
                lines.push(
                    Line::from(format!("▶ {label}  {}", if next { "(press h to reveal)" } else { "" }))
                        .fg(if next { Color::Gray } else { Color::DarkGray }),
                );
            }
        }
        f.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(Block::bordered().border_type(BorderType::Rounded).padding(Padding::horizontal(1))),
            area,
        );
    }
}

#[cfg(test)]
mod tests;
