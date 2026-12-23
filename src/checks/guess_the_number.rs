use super::CheckResult;
use crate::problems::guess_the_number::{bot_play, check_guess, next_guess, Hint};

fn hints_are_correct() -> CheckResult {
    ensure_eq!(check_guess(10, 50), Hint::TooLow, "check_guess(guess 10, secret 50)");
    ensure_eq!(check_guess(90, 50), Hint::TooHigh, "check_guess(guess 90, secret 50)");
    ensure_eq!(check_guess(50, 50), Hint::Correct, "check_guess(guess 50, secret 50)");
    ensure_eq!(check_guess(0, 0), Hint::Correct, "check_guess(0, 0)");
    ensure_eq!(check_guess(u32::MAX, 0), Hint::TooHigh, "check_guess(u32::MAX, 0)");
    Ok(())
}

fn next_guess_stays_in_range() -> CheckResult {
    for (lo, hi) in [(1, 100), (1, 1), (5, 6), (50, 51), (0, 0), (0, 10)] {
        let g = next_guess(lo, hi);
        ensure!((lo..=hi).contains(&g), "next_guess({lo}, {hi}) returned {g}, outside the range");
    }
    Ok(())
}

fn next_guess_near_u32_max() -> CheckResult {
    let (lo, hi) = (u32::MAX - 10, u32::MAX);
    let g = next_guess(lo, hi);
    ensure!((lo..=hi).contains(&g), "next_guess({lo}, {hi}) returned {g}, outside the range");
    Ok(())
}

fn play(secret: u32, lo: u32, hi: u32, max: usize) -> CheckResult {
    let g = bot_play(secret, lo, hi);
    ensure!(!g.is_empty(), "bot_play({secret}, {lo}, {hi}) made no guesses");
    ensure_eq!(*g.last().unwrap(), secret, "last guess should be the secret. guesses: {g:?}");
    ensure!(
        g.len() <= max,
        "bot needed {} guesses for secret {secret} in {lo}..={hi}; should be <= {max}\n  guesses: {g:?}",
        g.len()
    );
    let (mut l, mut h) = (lo, hi);
    for (i, &x) in g.iter().enumerate() {
        ensure!(
            (l..=h).contains(&x),
            "guess #{} ({x}) ignores earlier hints; the secret must be in {l}..={h}\n  guesses: {g:?}",
            i + 1
        );
        if x < secret {
            l = x + 1;
        } else if x > secret {
            h = x - 1;
        } else {
            ensure_eq!(i + 1, g.len(), "bot kept guessing after it found the secret: {g:?}");
        }
    }
    Ok(())
}

fn bot_wins_1_to_100_in_7() -> CheckResult {
    for s in 1..=100 {
        play(s, 1, 100, 7)?;
    }
    Ok(())
}

fn bot_handles_one_number_range() -> CheckResult {
    play(42, 42, 42, 1)
}

fn bot_wins_huge_range_in_20() -> CheckResult {
    for s in [1, 123_457, 500_000, 999_999, 1_000_000] {
        play(s, 1, 1_000_000, 20)?;
    }
    Ok(())
}

register!(
    hints_are_correct,
    next_guess_stays_in_range,
    next_guess_near_u32_max,
    bot_wins_1_to_100_in_7,
    bot_handles_one_number_range,
    bot_wins_huge_range_in_20,
);
