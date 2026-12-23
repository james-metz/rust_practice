//! Test cases for every problem.
//!
//! Each check is a plain `fn() -> Result<(), String>`. The `register!` macro
//! turns the list into a `CHECKS` table for the TUI and into ordinary
//! `#[test]`s, so `cargo test fizzbuzz` works too.

use std::time::Duration;

use crate::guard::{self, Outcome};

pub type CheckResult = Result<(), String>;
pub type CheckFn = fn() -> CheckResult;

/// Fail the check with a message unless `cond` holds.
macro_rules! ensure {
    ($cond:expr, $($msg:tt)+) => {
        if !$cond {
            return Err(format!($($msg)+));
        }
    };
}

/// Fail the check unless `actual == expected`, showing both values.
macro_rules! ensure_eq {
    ($actual:expr, $expected:expr, $($ctx:tt)+) => {{
        let actual = $actual;
        let expected = $expected;
        if actual != expected {
            return Err(format!(
                "{}\n  expected: {:?}\n       got: {:?}",
                format!($($ctx)+),
                expected,
                actual
            ));
        }
    }};
}

/// Register a module's checks for both the TUI and `cargo test`.
macro_rules! register {
    ($($name:ident),* $(,)?) => {
        pub const CHECKS: &[(&str, $crate::checks::CheckFn)] =
            &[$((stringify!($name), $name as $crate::checks::CheckFn)),*];

        #[cfg(test)]
        mod tests {
            $(
                #[test]
                fn $name() {
                    $crate::checks::assert_check(super::$name);
                }
            )*
        }
    };
}

pub mod oracle;

mod binary_search;
mod eight_queens;
mod fizzbuzz;
mod game_of_life;
mod guess_the_number;
mod knights_tour;
mod maze_solver;
mod palindrome_anagram_check;
mod prime_and_factorial;
mod sorting;
mod sudoku;
mod tower_of_hanoi;

/// The result of running one check.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Pass,
    Fail(String),
    Todo,
    Panic(String),
    Timeout,
}

pub fn run_check(f: CheckFn, timeout: Duration) -> Status {
    match guard::run(timeout, f) {
        Outcome::Ok(Ok(())) => Status::Pass,
        Outcome::Ok(Err(msg)) => Status::Fail(msg),
        Outcome::Todo => Status::Todo,
        Outcome::Panic(msg) => Status::Panic(msg),
        Outcome::Timeout => Status::Timeout,
    }
}

/// Used by the generated `#[test]`s.
pub fn assert_check(f: CheckFn) {
    match run_check(f, Duration::from_secs(10)) {
        Status::Pass => {}
        Status::Fail(msg) => panic!("{msg}"),
        Status::Todo => panic!("not implemented yet (still a todo!())"),
        Status::Panic(msg) => panic!("your code panicked: {msg}"),
        Status::Timeout => panic!("timed out after 10s (infinite loop, or too slow?)"),
    }
}

pub struct Problem {
    pub id: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    pub summary: &'static str,
    /// One of the extra problems (not from the original list).
    pub bonus: bool,
    pub checks: &'static [(&'static str, CheckFn)],
}

pub fn all() -> Vec<Problem> {
    vec![
        Problem {
            id: "fizzbuzz",
            title: "FizzBuzz",
            file: "src/problems/fizzbuzz.rs",
            summary: "Fizz on multiples of 3, Buzz on 5, FizzBuzz on both. Watch the 10x10 board fill in and look for red cells.",
            bonus: false,
            checks: fizzbuzz::CHECKS,
        },
        Problem {
            id: "binary_search",
            title: "Binary Search",
            file: "src/problems/binary_search.rs",
            summary: "Find a target in a sorted array in O(log n) probes. Watch your search range shrink one probe at a time.",
            bonus: false,
            checks: binary_search::CHECKS,
        },
        Problem {
            id: "guess_the_number",
            title: "Guess the Number",
            file: "src/problems/guess_the_number.rs",
            summary: "Play higher/lower against your own check_guess, then watch the bot you wrote play it.",
            bonus: false,
            checks: guess_the_number::CHECKS,
        },
        Problem {
            id: "palindrome_anagram_check",
            title: "Palindromes & Anagrams",
            file: "src/problems/palindrome_anagram_check.rs",
            summary: "Type phrases and watch your palindrome and anagram checkers react live, with mirror and letter-count views.",
            bonus: false,
            checks: palindrome_anagram_check::CHECKS,
        },
        Problem {
            id: "prime_and_factorial",
            title: "Primes & Factorials",
            file: "src/problems/prime_and_factorial.rs",
            summary: "Primality, the Sieve of Eratosthenes, factorization and overflow-safe factorials. Includes an Ulam spiral drawn by your is_prime.",
            bonus: false,
            checks: prime_and_factorial::CHECKS,
        },
        Problem {
            id: "tower_of_hanoi",
            title: "Tower of Hanoi",
            file: "src/problems/tower_of_hanoi.rs",
            summary: "Classic recursion. Watch your solution move the discs, or play it yourself and try for the optimal move count.",
            bonus: false,
            checks: tower_of_hanoi::CHECKS,
        },
        Problem {
            id: "eight_queens",
            title: "Eight Queens",
            file: "src/problems/eight_queens.rs",
            summary: "Backtracking on an N x N board. Watch your solver place queens, hit dead ends and back up.",
            bonus: false,
            checks: eight_queens::CHECKS,
        },
        Problem {
            id: "knights_tour",
            title: "Knight's Tour",
            file: "src/problems/knights_tour.rs",
            summary: "Visit every square exactly once with a knight. Watch your tour, or try to do it by hand.",
            bonus: false,
            checks: knights_tour::CHECKS,
        },
        Problem {
            id: "sorting",
            title: "Sorting Race",
            file: "src/problems/sorting.rs",
            summary: "Bubble, insertion, selection and quick sort as animated bar charts. Which one finishes in the fewest steps?",
            bonus: true,
            checks: sorting::CHECKS,
        },
        Problem {
            id: "game_of_life",
            title: "Game of Life",
            file: "src/problems/game_of_life.rs",
            summary: "Conway's cellular automaton running on your rules. Draw cells, drop gliders, and see wrong cells in red.",
            bonus: true,
            checks: game_of_life::CHECKS,
        },
        Problem {
            id: "maze_solver",
            title: "Maze Solver",
            file: "src/problems/maze_solver.rs",
            summary: "Shortest path through random mazes. Watch your search spread out, then see whether your path is optimal.",
            bonus: true,
            checks: maze_solver::CHECKS,
        },
        Problem {
            id: "sudoku",
            title: "Sudoku",
            file: "src/problems/sudoku.rs",
            summary: "Play sudoku with your is_valid_placement as the referee, then let your solver finish the board.",
            bonus: true,
            checks: sudoku::CHECKS,
        },
    ]
}
