use super::{oracle, CheckResult};
use crate::problems::prime_and_factorial::{factorial, is_prime, prime_factors, sieve};

fn primes_up_to_100() -> CheckResult {
    for n in 0..=100u64 {
        ensure_eq!(is_prime(n), oracle::is_prime(n), "is_prime({n})");
    }
    Ok(())
}

fn tricky_composites() -> CheckResult {
    // 561 and 1105 are Carmichael numbers; 9409 = 97^2
    for n in [561u64, 1105, 7917, 9409, 1_000_000, 999_999_999_999] {
        ensure_eq!(is_prime(n), false, "is_prime({n})");
    }
    Ok(())
}

fn big_primes() -> CheckResult {
    for n in [7919u64, 104_729, 1_000_000_007, 999_999_999_989] {
        ensure_eq!(is_prime(n), true, "is_prime({n})");
    }
    Ok(())
}

fn sieve_small() -> CheckResult {
    ensure_eq!(sieve(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29], "sieve(30)");
    ensure_eq!(sieve(0), Vec::<usize>::new(), "sieve(0)");
    ensure_eq!(sieve(1), Vec::<usize>::new(), "sieve(1)");
    ensure_eq!(sieve(2), vec![2], "sieve(2)");
    Ok(())
}

fn sieve_large() -> CheckResult {
    let p = sieve(100_000);
    ensure_eq!(p.len(), 9592, "how many primes sieve(100_000) found");
    ensure_eq!(p.last(), Some(&99_991), "largest prime <= 100,000");
    Ok(())
}

fn factors_small() -> CheckResult {
    for (n, want) in [
        (1u64, vec![]),
        (2, vec![2]),
        (12, vec![2, 2, 3]),
        (97, vec![97]),
        (360, vec![2, 2, 2, 3, 3, 5]),
        (1024, vec![2; 10]),
    ] {
        ensure_eq!(prime_factors(n), want, "prime_factors({n})");
    }
    Ok(())
}

fn factors_multiply_back() -> CheckResult {
    for n in 2..=3000u64 {
        let f = prime_factors(n);
        ensure_eq!(f.iter().product::<u64>(), n, "product of prime_factors({n}) = {f:?}");
        ensure!(f.windows(2).all(|w| w[0] <= w[1]), "prime_factors({n}) = {f:?} isn't in ascending order");
        ensure!(f.iter().all(|&p| oracle::is_prime(p)), "prime_factors({n}) = {f:?} contains a non-prime");
    }
    Ok(())
}

fn factors_big() -> CheckResult {
    ensure_eq!(prime_factors(600_851_475_143), vec![71, 839, 1471, 6857], "prime_factors(600_851_475_143)");
    ensure_eq!(prime_factors(1_000_000_007), vec![1_000_000_007], "prime_factors(1_000_000_007)");
    Ok(())
}

fn factorial_small() -> CheckResult {
    for (n, want) in [(0u32, 1u128), (1, 1), (5, 120), (10, 3_628_800), (20, 2_432_902_008_176_640_000)] {
        ensure_eq!(factorial(n), Some(want), "factorial({n})");
    }
    Ok(())
}

fn factorial_overflow() -> CheckResult {
    ensure_eq!(factorial(34), oracle::factorial(34), "factorial(34), the largest that fits in u128");
    ensure_eq!(factorial(35), None, "factorial(35) overflows u128");
    ensure_eq!(factorial(100), None, "factorial(100)");
    Ok(())
}

register!(
    primes_up_to_100,
    tricky_composites,
    big_primes,
    sieve_small,
    sieve_large,
    factors_small,
    factors_multiply_back,
    factors_big,
    factorial_small,
    factorial_overflow,
);
