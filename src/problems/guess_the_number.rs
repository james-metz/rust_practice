//! # Guess the Number
//!
//! The classic game: a secret number is hidden in a range, and each guess
//! gets a "too low" / "too high" / "correct" hint.
//!
//! In the arcade you can play it yourself (using your `check_guess`) and
//! then watch your bot (`bot_play`) play it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    TooLow,
    TooHigh,
    Correct,
}

/// Compare a guess to the secret.
pub fn check_guess(guess: u32, secret: u32) -> Hint {
    todo!()
}

/// The bot's strategy: given that the secret is somewhere in `low..=high`
/// (inclusive), what should it guess next? Pick the guess that cuts the
/// range in half.
///
/// Careful: `low` and `high` can be close to `u32::MAX`.
pub fn next_guess(low: u32, high: u32) -> u32 {
    todo!()
}

/// Play a full game: the secret is in `low..=high`. Use `next_guess` and
/// `check_guess` until you hit the secret. Return every guess you made, in
/// order (the last one is the secret).
///
/// From 1..=100 the bot should never need more than 7 guesses.
pub fn bot_play(secret: u32, low: u32, high: u32) -> Vec<u32> {
    todo!()
}
