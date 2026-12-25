//! # Guess the Number
//!
//! The classic game: a secret number is hidden in a range, and each guess
//! gets a "too low" / "too high" / "correct" hint.
//!
//! In the arcade you can play it yourself (using your `check_guess`) and
//! then watch your bot (`bot_play`) play it.

use crate::problems::guess_the_number::Hint::{Correct, TooHigh, TooLow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    TooLow,
    TooHigh,
    Correct,
}

/// Compare a guess to the secret.
pub fn check_guess(guess: u32, secret: u32) -> Hint {
    if guess == secret {
        return Hint::Correct;
    } else if guess < secret {
        return Hint::TooLow;
    } else {
        return Hint::TooHigh;
    }
}

/// The bot's strategy: given that the secret is somewhere in `low..=high`
/// (inclusive), what should it guess next? Pick the guess that cuts the
/// range in half.
///
/// Careful: `low` and `high` can be close to `u32::MAX`.
pub fn next_guess(low: u32, high: u32) -> u32 {
    if low == high {
        return low;
    } else if low > high {
        return low;
    } else {
        let diff = high - low;
        let middle = diff / 2;

        return low + middle;
    }
}

/// Play a full game: the secret is in `low..=high`. Use `next_guess` and
/// `check_guess` until you hit the secret. Return every guess you made, in
/// order (the last one is the secret).
///
/// From 1..=100 the bot should never need more than 7 guesses.
pub fn bot_play(secret: u32, low: u32, high: u32) -> Vec<u32> {
    let mut guesses: Vec<u32> = vec![];

    let mut new_low = low.clone();
    let mut new_high = high.clone();
    loop {
        // guess
        let guess = next_guess(new_low, new_high);
        guesses.push(guess);

        let check = check_guess(guess, secret);

        // should loop terminate
        if check == Correct {
            break; // win condition
        }
        if guesses.len() as u64 > u64::from(high - low) {
            panic!("Guess count exceeded possible numbers, this should never happen."); // too many guesses.
        }

        // adjust window of possible options
        if check == TooHigh {
            new_high = guess - 1;
        }
        if check == TooLow {
            new_low = guess + 1;
        }
    }

    return guesses;
}
