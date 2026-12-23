# Hints

Spoiler-free until you click. Each problem's hints go from a gentle nudge to the full algorithm.
No code, just the ideas. (They're also in the arcade: open a problem, go to the Hints tab, press `h`.)

## FizzBuzz

`src/problems/fizzbuzz.rs`

<details>
<summary>Hint 1</summary>

The remainder operator `%` tells you divisibility: n is divisible by k exactly when n % k == 0.

</details>

<details>
<summary>Hint 2</summary>

Order matters. A multiple of 15 is also a multiple of 3, so if you test 3 first you'll print "Fizz" for 15. Test the most specific case (both 3 and 5, i.e. 15) first.

</details>

<details>
<summary>Hint 3</summary>

A neat alternative is to match on the pair of remainders (n % 3, n % 5): (0, 0) is FizzBuzz, (0, anything) is Fizz, (anything, 0) is Buzz, and everything else is the number.

</details>

<details>
<summary>Full approach</summary>

For the sequence version, loop (or map over a range) from 1 through n inclusive and call your single-number function on each. Ranges written `1..=n` include n; when n is 0 the range is empty, which gives you the empty Vec for free.

</details>

## Binary Search

`src/problems/binary_search.rs`

<details>
<summary>Hint 1</summary>

Keep track of a window of indices where the target could still be. Start with the whole slice. Every probe should throw away about half of the window.

</details>

<details>
<summary>Hint 2</summary>

Probe the middle of the window. If that value equals the target, you're done. If it's smaller than the target, the target can only be to the right of the middle. If bigger, only to the left.

</details>

<details>
<summary>Hint 3</summary>

Use a half-open window [lo, hi): lo is the first candidate index and hi is one past the last. Start with lo = 0, hi = len. Loop while lo < hi. Middle is lo + (hi - lo) / 2. If the middle value is too small, set lo = mid + 1. If too big, set hi = mid (not mid - 1, because hi is exclusive). This avoids usize underflow at index 0 entirely.

</details>

<details>
<summary>Hint 4</summary>

Remember to push `mid` into `probes` every time you read the value at mid. If the loop ends because the window is empty, return None.

</details>

<details>
<summary>Full approach</summary>

lower_bound uses the same half-open window but never stops early: if the middle value is < target, set lo = mid + 1, otherwise (>= target) set hi = mid. When lo == hi, that index is the first position whose value is >= target, and it can be len if every element is smaller.

</details>

## Guess the Number

`src/problems/guess_the_number.rs`

<details>
<summary>Hint 1</summary>

check_guess is a three-way comparison. Rust's `Ord::cmp` returns `Ordering::Less`, `Equal` or `Greater`, which map neatly onto TooLow, Correct and TooHigh.

</details>

<details>
<summary>Hint 2</summary>

The best strategy always guesses the middle of the remaining range, which is binary search again. Each answer halves the range, so 100 numbers takes at most ceil(log2(101)) = 7 guesses.

</details>

<details>
<summary>Hint 3</summary>

Computing the middle as (low + high) / 2 overflows when both are near u32::MAX (and debug builds panic on overflow). Use low + (high - low) / 2 instead, which never exceeds high.

</details>

<details>
<summary>Full approach</summary>

bot_play: keep low and high. Loop: guess = next_guess(low, high), record it, then ask check_guess. Correct: stop and return the list. TooLow: the secret is above the guess, so low = guess + 1. TooHigh: high = guess - 1. Because the guess is always strictly inside the range when it's wrong, these never overflow or underflow for valid input.

</details>

## Palindromes & Anagrams

`src/problems/palindrome_anagram_check.rs`

<details>
<summary>Hint 1</summary>

Start by cleaning the input: keep only characters where `is_alphanumeric()` is true and convert them to lowercase. After that both problems are about the cleaned sequence of chars.

</details>

<details>
<summary>Hint 2</summary>

Palindrome: compare the cleaned sequence with its reverse. Or use two indices, one at each end, moving inward; if any pair differs, it isn't a palindrome. Iterators have `.rev()`, and `Iterator::eq` compares two iterators element by element.

</details>

<details>
<summary>Hint 3</summary>

Anagram: two strings are anagrams when their cleaned characters are the same multiset. The easiest test is to sort both cleaned Vec<char>s and compare them. Alternatively, count occurrences in a HashMap (or a fixed array for a-z), adding for one string and subtracting for the other, and check that every count ends at zero.

</details>

<details>
<summary>Hint 4</summary>

Longest palindromic substring: work on a Vec<char> so indexing is easy. Every palindrome has a center, either a single character (odd length) or the gap between two characters (even length). There are 2n - 1 possible centers.

</details>

<details>
<summary>Full approach</summary>

For each center, expand outward while the characters on both sides are equal; that gives the longest palindrome around that center. Track the best start and length seen so far, and only replace it when you find a strictly longer one. If you visit centers from left to right, ties keep the earliest. This is O(n^2) time and O(1) extra space, plenty fast here.

</details>

## Primes & Factorials

`src/problems/prime_and_factorial.rs`

<details>
<summary>Hint 1</summary>

is_prime: n < 2 is not prime. Otherwise n is prime when no number d with 2 <= d <= sqrt(n) divides it. If n = a * b, one of a or b is at most sqrt(n), so you never need to look past it.

</details>

<details>
<summary>Hint 2</summary>

Avoid floating-point sqrt: loop while d * d <= n. Skip even numbers after checking 2 to halve the work. For n around 10^12 that's at most about 500,000 divisions, which is fast.

</details>

<details>
<summary>Hint 3</summary>

Sieve of Eratosthenes: make a Vec<bool> of length limit + 1, all true, then mark 0 and 1 false. For each p from 2 while p * p <= limit, if p is still marked prime, mark every multiple of p starting at p * p as not prime (smaller multiples were already crossed off by smaller primes). Finally collect the indices still marked true. Watch out for limit = 0 or 1.

</details>

<details>
<summary>Hint 4</summary>

prime_factors: trial division again. Start with d = 2. While d * d <= n: while n is divisible by d, push d and divide n by d; then move on to the next d. Whatever is left at the end, if it's greater than 1, is itself a prime factor; push it. Dividing as you go makes this fast even for 600851475143.

</details>

<details>
<summary>Full approach</summary>

factorial: multiply 1 * 2 * ... * n, but use `checked_mul`, which returns None on overflow, instead of `*`. Iterator::try_fold, or a loop with the `?` operator on Options, makes this a few lines. 0! is 1 (the empty product).

</details>

## Tower of Hanoi

`src/problems/tower_of_hanoi.rs`

<details>
<summary>Hint 1</summary>

Think recursively. Forget how to move the whole tower and ask: what has to be true right before the biggest disc moves?

</details>

<details>
<summary>Hint 2</summary>

The biggest disc can only move when every other disc is out of the way, all stacked on the spare peg. After it moves, those n - 1 discs need to go on top of it.

</details>

<details>
<summary>Hint 3</summary>

So to move n discs from `from` to `to` using `via`: (1) move n - 1 discs from `from` to `via`, using `to` as the spare; (2) move the single biggest disc from `from` to `to` (push that move); (3) move the n - 1 discs from `via` to `to`, using `from` as the spare.

</details>

<details>
<summary>Full approach</summary>

The base case is n == 0: do nothing. That handles n = 1 automatically, since steps 1 and 3 become no-ops. The move count satisfies M(n) = 2 M(n-1) + 1, which works out to 2^n - 1, and this is provably optimal.

</details>

## Eight Queens

`src/problems/eight_queens.rs`

<details>
<summary>Hint 1</summary>

One queen per row means you only choose a column for each row. queens[row] = col. Two queens clash if they share a column or a diagonal.

</details>

<details>
<summary>Hint 2</summary>

is_safe: the new queen goes in row r = queens.len() at column c. It clashes with an existing queen at (row, col) if col == c, or if the row distance equals the column distance: |r - row| == |c - col| (that's a diagonal). `usize::abs_diff` is handy here.

</details>

<details>
<summary>Hint 3</summary>

Backtracking: a recursive helper that places a queen in the next row. Try each column; if it's safe, push it (and push a trace snapshot), recurse into the next row, and if that recursion succeeds, you're done. If not, pop the queen off (take another trace snapshot) and try the next column. If no column works, return failure so the caller backs up.

</details>

<details>
<summary>Hint 4</summary>

The recursion succeeds when queens.len() == n, i.e. every row has a queen. For n = 0 or 1 that's immediate. n = 2 and n = 3 have no solutions, and your search will discover that by exhausting every option.

</details>

<details>
<summary>Full approach</summary>

count_n_queens: same backtracking, but don't stop at the first solution. When queens.len() == n add 1 to a counter, then keep exploring. Return the total. (8 -> 92.) You don't need the trace for counting.

</details>

## Knight's Tour

`src/problems/knights_tour.rs`

<details>
<summary>Hint 1</summary>

knight_moves: a knight moves (±1, ±2) or (±2, ±1), which is 8 offsets. Convert the position to signed integers (i64/isize), add each offset, and keep the results with 0 <= row < n and 0 <= col < n.

</details>

<details>
<summary>Hint 2</summary>

A basic backtracking search: keep the path so far and a visited grid. From the last square, try each unvisited knight move: mark it, push it, recurse; if that fails, unmark and pop. Success when the path has n * n squares. This works for 5x5 but is hopelessly slow on 8x8.

</details>

<details>
<summary>Hint 3</summary>

Warnsdorff's rule is a heuristic that makes the tour almost instant: always move to the square that has the FEWEST onward moves (count the unvisited squares reachable from each candidate). Squares in corners and along edges have few exits, so visiting them early avoids stranding them.

</details>

<details>
<summary>Hint 4</summary>

Best of both: run your backtracking search, but try the candidate moves in Warnsdorff order (sort candidates by their number of unvisited onward moves, smallest first). It finds 8x8 tours with little or no backtracking, and it still correctly returns None for 3x3 and 4x4, where no tour exists, by exhausting the search.

</details>

<details>
<summary>Full approach</summary>

Edge cases: n = 1 is just [start]. On 5x5 a tour can only start on a square where (row + col) is even (the majority colour). The 3x3 search terminates quickly because the center square can never be reached.

</details>

## Sorting Race (bonus)

`src/problems/sorting.rs`

<details>
<summary>Hint 1</summary>

All four algorithms only need `arr.swap(i, j)` and comparisons. After each swap (or write), push `arr.to_vec()` onto frames.

</details>

<details>
<summary>Hint 2</summary>

Bubble sort: make passes over the array. In each pass compare every adjacent pair (j, j+1) and swap if they're out of order. After pass k the largest k elements are in their final places at the end, so each pass can stop one earlier. If a pass makes no swaps, the array is sorted and you can stop early.

</details>

<details>
<summary>Hint 3</summary>

Insertion sort: for i from 1 to len-1, take arr[i] and slide it left past every larger element. The simplest version swaps it with its left neighbour while the left neighbour is bigger (j > 0 && arr[j-1] > arr[j]). Everything left of i is always sorted.

</details>

<details>
<summary>Hint 4</summary>

Selection sort: for each position i from the start, scan i..len for the index of the smallest element, then swap it into position i (only if it isn't already there, which saves a frame).

</details>

<details>
<summary>Full approach</summary>

Quick sort (Lomuto partition): pick the last element of the range [lo, hi] as the pivot. Walk j from lo to hi-1 with a 'store' index starting at lo; whenever arr[j] < pivot, swap arr[j] with arr[store] and advance store. Finally swap the pivot (arr[hi]) into arr[store]. Now everything left of store is smaller and everything right is >= pivot. Recurse on [lo, store-1] and [store+1, hi]. Use signed indices or check bounds carefully: when store is 0, store-1 underflows a usize, so guard with lo < hi checks.

</details>

## Game of Life (bonus)

`src/problems/game_of_life.rs`

<details>
<summary>Hint 1</summary>

count_neighbors: look at the 3x3 block around (row, col) using offsets -1, 0, +1 in each direction, skip the (0, 0) offset (that's the cell itself), and count live cells. Cells off the grid count as dead.

</details>

<details>
<summary>Hint 2</summary>

The tricky part is bounds with usize: row - 1 underflows at row 0. Either convert to signed integers (row as i64 + dr) and check 0 <= r < rows before indexing, or use `checked_sub` and `.get()`, which returns None out of bounds: `grid.get(r).and_then(|line| line.get(c))`.

</details>

<details>
<summary>Hint 3</summary>

next_generation must read only the OLD grid. Build a brand new grid of the same shape and fill each cell from the old one. If you update in place, earlier cells' new values pollute later cells' neighbour counts.

</details>

<details>
<summary>Full approach</summary>

The rule fits in a single match on (alive, neighbours): (true, 2) or (true, 3) survives, (false, 3) is born, anything else is dead. Equivalently: alive next turn if neighbours == 3, or if alive now and neighbours == 2.

</details>

## Maze Solver (bonus)

`src/problems/maze_solver.rs`

<details>
<summary>Hint 1</summary>

Treat the maze as a graph: each open cell is a node and is connected to its up/down/left/right open neighbours. You want the shortest path in an unweighted graph, which is exactly what breadth-first search (BFS) gives you.

</details>

<details>
<summary>Hint 2</summary>

Depth-first search finds A path, but not necessarily the shortest one (it'll wander). BFS explores in rings of increasing distance from S, so the first time it reaches E, it got there by a shortest route.

</details>

<details>
<summary>Hint 3</summary>

BFS: find S. Put it in a VecDeque and mark it seen. Loop: pop_front a cell (push it onto `visited` here). If it's E, stop. Otherwise, for each in-bounds, non-wall, unseen neighbour: mark it seen, remember which cell you came from (a 'parent' grid of Option<(usize, usize)>), and push_back it. If the queue empties without reaching E, return None.

</details>

<details>
<summary>Hint 4</summary>

Mark cells as seen when you ENQUEUE them, not when you dequeue them, or the same cell can be added many times.

</details>

<details>
<summary>Full approach</summary>

To rebuild the path, start at E and follow parent links back to S, pushing each cell, then reverse the Vec so it runs S to E. Bounds: use signed arithmetic or `checked_sub` for the 'up' and 'left' neighbours so row 0 and col 0 don't underflow.

</details>

## Sudoku (bonus)

`src/problems/sudoku.rs`

<details>
<summary>Hint 1</summary>

is_valid_placement: check three things. (1) No other cell in the row has the digit. (2) No other cell in the column has it. (3) No other cell in the 3x3 box has it. Skip the cell (row, col) itself in all three.

</details>

<details>
<summary>Hint 2</summary>

The top-left corner of the box containing (row, col) is (row / 3 * 3, col / 3 * 3). Integer division does the rounding down for you. Loop over the 3x3 cells from there.

</details>

<details>
<summary>Hint 3</summary>

solve_sudoku with backtracking: find the first empty cell (a 0). If there are none, the board is solved: return true. Otherwise try digits 1 through 9: for each one that is_valid_placement allows, write it, and recursively solve the rest. If the recursion returns true, return true. If not, set the cell back to 0 and try the next digit. If no digit works, return false so the caller backtracks.

</details>

<details>
<summary>Hint 4</summary>

Because you only ever write into cells that were 0, and you reset them to 0 when backtracking, the givens are never touched and an unsolvable board is left as it started.

</details>

<details>
<summary>Full approach</summary>

Speed-up (useful for the 'hardest' puzzle): instead of the first empty cell, pick the empty cell with the FEWEST valid digits. Cells with one option are forced, and cells with zero options mean you can backtrack immediately. Plain backtracking still solves every puzzle here within the time limit, though.

</details>

