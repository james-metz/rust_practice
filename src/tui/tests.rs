//! Smoke tests: render every screen at several sizes and mash keys, to make
//! sure the arcade itself never panics (whether or not the problems are
//! solved yet).

use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

use super::*;

const SIZES: [(u16, u16); 4] = [(80, 24), (120, 40), (200, 60), (40, 12)];

fn key(c: KeyCode) -> KeyEvent {
    KeyEvent::new(c, KeyModifiers::NONE)
}

fn keys() -> Vec<KeyCode> {
    let mut v: Vec<KeyCode> = " sne[]+-=123456789rpcgmbuhx0"
        .chars()
        .map(KeyCode::Char)
        .collect();
    v.extend([KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right, KeyCode::Enter, KeyCode::Backspace, KeyCode::Home, KeyCode::PageDown]);
    v
}

#[test]
fn every_visualizer_renders_and_handles_keys() {
    practice::guard::quiet_panics();
    for p in checks::all() {
        for (w, h) in SIZES {
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            let mut v = viz::make(p.id);
            term.draw(|f| v.render(f, f.area())).unwrap();
            for k in keys() {
                v.on_key(key(k));
                for _ in 0..3 {
                    v.tick();
                }
                term.draw(|f| v.render(f, f.area())).unwrap();
            }
            for _ in 0..200 {
                v.tick();
            }
            term.draw(|f| v.render(f, f.area())).unwrap();
        }
    }
}

#[test]
fn menu_and_tabs_render() {
    practice::guard::quiet_panics();
    let mut app = App::new(None);
    for (w, h) in SIZES {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| app.render(f)).unwrap();
        for i in 0..app.problems.len() {
            app.selected = i;
            app.open();
            for _ in 0..3 {
                term.draw(|f| app.render(f)).unwrap();
                app.on_key(key(KeyCode::Char('h')));
                app.on_key(key(KeyCode::Tab));
            }
            app.on_key(key(KeyCode::Esc));
            term.draw(|f| app.render(f)).unwrap();
        }
    }
}

