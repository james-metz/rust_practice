//! Rust practice arcade.
//!
//! * `problems/`: your solutions (the only place you need to edit)
//! * `checks/`: the test cases, shared by `cargo test` and the TUI
//! * `guard`: runs your code on a separate thread so panics, `todo!()`s and
//!   infinite loops don't take the whole app down

pub mod checks;
pub mod guard;
pub mod hints;
pub mod problems;
