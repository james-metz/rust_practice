//! One interactive visualizer per problem.

mod binary_search;
mod fizzbuzz;
mod guess;
mod hanoi;
mod knights;
mod life;
mod maze;
mod palindrome;
mod primes;
mod queens;
mod sorting;
mod sudoku;

use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::Rect;
use ratatui::Frame;

pub trait Viz {
    /// Key hints for the footer.
    fn keys(&self) -> Vec<(&'static str, &'static str)>;
    fn on_key(&mut self, key: KeyEvent);
    /// Called ~30 times a second while visible.
    fn tick(&mut self) {}
    fn render(&mut self, f: &mut Frame, area: Rect);
    /// If true, letter keys go to the visualizer instead of global shortcuts.
    fn captures_text(&self) -> bool {
        false
    }
}

pub fn make(id: &str) -> Box<dyn Viz> {
    match id {
        "fizzbuzz" => Box::new(fizzbuzz::FizzViz::new()),
        "binary_search" => Box::new(binary_search::SearchViz::new()),
        "guess_the_number" => Box::new(guess::GuessViz::new()),
        "palindrome_anagram_check" => Box::new(palindrome::PalViz::new()),
        "prime_and_factorial" => Box::new(primes::PrimeViz::new()),
        "tower_of_hanoi" => Box::new(hanoi::HanoiViz::new()),
        "eight_queens" => Box::new(queens::QueensViz::new()),
        "knights_tour" => Box::new(knights::KnightsViz::new()),
        "sorting" => Box::new(sorting::SortViz::new()),
        "game_of_life" => Box::new(life::LifeViz::new()),
        "maze_solver" => Box::new(maze::MazeViz::new()),
        "sudoku" => Box::new(sudoku::SudokuViz::new()),
        other => panic!("no visualizer for {other}"),
    }
}
