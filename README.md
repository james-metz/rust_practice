# Rust Practice Arcade 🦀

Classic programming problems with unit tests, visualizations and a
terminal UI (ratatui) for watching your code work.

```sh
cargo run              # the arcade
cargo test fizzbuzz    # one problem's tests
cargo test             # everything
```

## How it works

1. Pick a problem in the arcade (or open its file directly).
2. Replace the `todo!()`s in `src/problems/<problem>.rs`. **These are the only files you need to edit.**
3. Press **R** in the arcade. It recompiles, relaunches, and reopens the problem you were on.
   If there's a compile error you'll see it in the terminal; fix it and run `cargo run` again.

Each problem has three tabs (switch with **Tab**):

| Tab   | What it does |
|-------|--------------|
| Play  | A live visualization or mini-game driven by *your* code |
| Tests | The same checks as `cargo test`, with failure details |
| Hints | Hints revealed one at a time with **h**, from a nudge to the full approach (no code) |

Your code runs on a sandboxed thread, so a `todo!()`, a panic or an infinite
loop shows a message instead of crashing the arcade.

## Problems

| Problem | File | What you'll see |
|---|---|---|
| FizzBuzz | `fizzbuzz.rs` | 10×10 board that lights up; wrong cells turn red |
| Binary Search | `binary_search.rs` | Your probes, step by step, as the search window shrinks |
| Guess the Number | `guess_the_number.rs` | Play against your `check_guess`, then watch your bot |
| Palindromes & Anagrams | `palindrome_anagram_check.rs` | Type phrases; mirror view and letter-count bars |
| Primes & Factorials | `prime_and_factorial.rs` | Number grid, factorizations, Ulam spiral (`u`) |
| Tower of Hanoi | `tower_of_hanoi.rs` | Animated discs; press `p` to play yourself |
| Eight Queens | `eight_queens.rs` | Your backtracking animated, with attacked squares shaded |
| Knight's Tour | `knights_tour.rs` | Animated tour; press `p` to try it by hand (with a Warnsdorff hint) |
| **Bonus:** Sorting Race | `sorting.rs` | Bubble, insertion, selection and quick sort as racing bar charts |
| **Bonus:** Game of Life | `game_of_life.rs` | Your rules running live; draw cells, drop gliders |
| **Bonus:** Maze Solver | `maze_solver.rs` | Random mazes; your search spreads, then your path is checked for optimality |
| **Bonus:** Sudoku | `sudoku.rs` | Play by hand with your validator as referee, then run your solver |

## Stuck?

* Hints tab in the arcade (press `h` to reveal the next one), or
* `HINTS.md`: every hint folded into a click-to-reveal block. Works offline in any Markdown viewer.
  Regenerate it with `cargo run -- --hints-md > HINTS.md`.

⚠ `src/checks/oracle.rs` contains reference answers used by the tests. Don't open it unless you want spoilers!

## Layout

```
src/problems/   ← your code
src/checks/     test cases (shared by cargo test and the arcade)
src/hints.rs    the hint text
src/guard.rs    runs your code safely on a separate thread
src/tui/        the arcade
```
