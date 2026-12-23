//! Runs user code on a separate thread with a timeout, turning panics into
//! values instead of crashing the caller.

use std::cell::RefCell;
use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Once};
use std::thread;
use std::time::Duration;

/// What happened when we ran some user code.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome<T> {
    Ok(T),
    /// The code hit a `todo!()` / `unimplemented!()`.
    Todo,
    /// The code panicked, with the panic message.
    Panic(String),
    /// The code didn't finish in time (it may still be running).
    Timeout,
}

impl<T> Outcome<T> {
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U> {
        match self {
            Outcome::Ok(v) => Outcome::Ok(f(v)),
            Outcome::Todo => Outcome::Todo,
            Outcome::Panic(m) => Outcome::Panic(m),
            Outcome::Timeout => Outcome::Timeout,
        }
    }

    pub fn as_ref(&self) -> Outcome<&T> {
        match self {
            Outcome::Ok(v) => Outcome::Ok(v),
            Outcome::Todo => Outcome::Todo,
            Outcome::Panic(m) => Outcome::Panic(m.clone()),
            Outcome::Timeout => Outcome::Timeout,
        }
    }

    pub fn ok(self) -> Option<T> {
        match self {
            Outcome::Ok(v) => Some(v),
            _ => None,
        }
    }

    pub fn is_ok(&self) -> bool {
        matches!(self, Outcome::Ok(_))
    }
}

const GUARD_THREAD: &str = "practice-guard";
static QUIET: AtomicBool = AtomicBool::new(false);
static HOOK: Once = Once::new();

thread_local! {
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn payload_str(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

fn install_hook() {
    HOOK.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if thread::current().name() == Some(GUARD_THREAD) {
                let msg = payload_str(info.payload());
                let loc = info
                    .location()
                    .map(|l| format!(" ({}:{})", l.file(), l.line()))
                    .unwrap_or_default();
                LAST_PANIC.with(|p| *p.borrow_mut() = Some(format!("{msg}{loc}")));
                if QUIET.load(Ordering::Relaxed) {
                    return;
                }
            }
            previous(info);
        }));
    });
}

/// Stop panics in guarded code from printing to the terminal (the TUI
/// shows them itself). Call this *after* `ratatui::init()`.
pub fn quiet_panics() {
    QUIET.store(true, Ordering::Relaxed);
    install_hook();
}

fn is_todo(msg: &str) -> bool {
    msg.starts_with("not yet implemented") || msg.starts_with("not implemented")
}

/// Run `f` on a fresh thread and wait at most `timeout` for it to finish.
pub fn run<T, F>(timeout: Duration, f: F) -> Outcome<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    install_hook();
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name(GUARD_THREAD.into())
        // Recursive solutions (knight's tour, mazes, ...) can go deep.
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let result = panic::catch_unwind(panic::AssertUnwindSafe(f)).map_err(|payload| {
                LAST_PANIC
                    .with(|p| p.borrow_mut().take())
                    .unwrap_or_else(|| payload_str(&*payload))
            });
            let _ = tx.send(result);
        });
    if let Err(e) = spawned {
        return Outcome::Panic(format!("couldn't start a thread: {e}"));
    }
    match rx.recv_timeout(timeout) {
        Ok(Ok(v)) => Outcome::Ok(v),
        Ok(Err(msg)) if is_todo(&msg) => Outcome::Todo,
        Ok(Err(msg)) => Outcome::Panic(msg),
        Err(mpsc::RecvTimeoutError::Timeout) => Outcome::Timeout,
        Err(mpsc::RecvTimeoutError::Disconnected) => Outcome::Panic("thread died".into()),
    }
}
