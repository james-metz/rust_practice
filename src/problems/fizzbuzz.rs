//! # FizzBuzz
//!
//! For a number `n`, return:
//! * `"FizzBuzz"` if `n` is divisible by both 3 and 5
//! * `"Fizz"` if `n` is divisible by 3
//! * `"Buzz"` if `n` is divisible by 5
//! * otherwise the number itself as a string, e.g. `"7"`
//!
//! (You already solved this one on your work machine, so paste it in!)

/// FizzBuzz for a single number.
pub fn fizzbuzz(n: u32) -> String {
    let mut f = false;
    let mut b = false;

    if n % 3 == 0 {
        f = true;
    }
    if n % 5 == 0 {
        b = true;
    }

    if f && b {
        return String::from("FizzBuzz");
    } else if f {
        return String::from("Fizz");
    } else if b {
        return String::from("Buzz");
    } else {
        return String::from(n.to_string());
    }
}

/// FizzBuzz for every number from 1 through `n` (inclusive).
/// `fizzbuzz_sequence(0)` is an empty Vec.
pub fn fizzbuzz_sequence(n: u32) -> Vec<String> {
    let mut count = 0;

    let mut result = Vec::new();
    loop {
        count += 1;
        if count > n {
            break;
        }
        result.push(fizzbuzz(count))
    }
    return result;
}
