//! The practice arcade TUI. Run with `cargo run`.
//!
//! Flags:
//!   --problem <id>   open straight into one problem (used by the rebuild key)
//!   --hints-md       print every hint as Markdown (used to generate HINTS.md)

mod tui;

use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--hints-md") {
        print_hints_markdown();
        return Ok(());
    }
    let start = args
        .iter()
        .position(|a| a == "--problem")
        .and_then(|i| args.get(i + 1).cloned());

    let mut terminal = ratatui::init();
    // Must come after ratatui::init so panics in *your* code don't trigger
    // ratatui's restore-the-terminal hook.
    practice::guard::quiet_panics();
    let result = tui::App::new(start).run(&mut terminal);
    ratatui::restore();

    match result? {
        tui::Exit::Quit => Ok(()),
        tui::Exit::Rebuild(problem) => rebuild(problem),
    }
}

/// Recompile and relaunch (`cargo run`), reopening the same problem.
fn rebuild(problem: Option<String>) -> io::Result<()> {
    println!("Rebuilding... (if there are compile errors, fix them and run `cargo run` again)\n");
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--"]).current_dir(env!("CARGO_MANIFEST_DIR"));
    if let Some(p) = problem {
        cmd.args(["--problem", &p]);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(cmd.exec()) // only returns on failure
    }
    #[cfg(not(unix))]
    {
        cmd.status()?;
        Ok(())
    }
}

fn print_hints_markdown() {
    println!("# Hints\n");
    println!("Spoiler-free until you click. Each problem's hints go from a gentle nudge to the full algorithm.");
    println!("No code, just the ideas. (They're also in the arcade: open a problem, go to the Hints tab, press `h`.)\n");
    for p in practice::checks::all() {
        println!("## {}{}\n", p.title, if p.bonus { " (bonus)" } else { "" });
        println!("`{}`\n", p.file);
        let hints = practice::hints::for_problem(p.id);
        for (i, h) in hints.iter().enumerate() {
            let label = if i + 1 == hints.len() { "Full approach".to_string() } else { format!("Hint {}", i + 1) };
            println!("<details>\n<summary>{label}</summary>\n\n{h}\n\n</details>\n");
        }
    }
}
