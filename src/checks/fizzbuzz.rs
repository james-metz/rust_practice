use super::{oracle, CheckResult};
use crate::problems::fizzbuzz::{fizzbuzz, fizzbuzz_sequence};

fn plain_numbers() -> CheckResult {
    for n in [1, 2, 4, 7, 98] {
        ensure_eq!(fizzbuzz(n), n.to_string(), "fizzbuzz({n})");
    }
    Ok(())
}

fn multiples_of_three() -> CheckResult {
    for n in [3, 6, 9, 33, 99] {
        ensure_eq!(fizzbuzz(n), "Fizz", "fizzbuzz({n})");
    }
    Ok(())
}

fn multiples_of_five() -> CheckResult {
    for n in [5, 10, 20, 50, 100] {
        ensure_eq!(fizzbuzz(n), "Buzz", "fizzbuzz({n})");
    }
    Ok(())
}

fn multiples_of_fifteen() -> CheckResult {
    for n in [15, 30, 45, 90] {
        ensure_eq!(fizzbuzz(n), "FizzBuzz", "fizzbuzz({n})");
    }
    Ok(())
}

fn first_hundred() -> CheckResult {
    for n in 1..=100 {
        ensure_eq!(fizzbuzz(n), oracle::fizzbuzz(n), "fizzbuzz({n})");
    }
    Ok(())
}

fn sequence_one_to_n() -> CheckResult {
    let expected: Vec<String> = (1..=15).map(oracle::fizzbuzz).collect();
    ensure_eq!(fizzbuzz_sequence(15), expected, "fizzbuzz_sequence(15)");
    ensure_eq!(fizzbuzz_sequence(0), Vec::<String>::new(), "fizzbuzz_sequence(0)");
    Ok(())
}

register!(plain_numbers, multiples_of_three, multiples_of_five, multiples_of_fifteen, first_hundred, sequence_one_to_n);
