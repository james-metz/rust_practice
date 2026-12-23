//! # Primes & Factorials

/// Is `n` prime? (0 and 1 are not prime.)
/// Must be fast enough for numbers around 10^12.
pub fn is_prime(n: u64) -> bool {
    todo!()
}

/// Every prime `<= limit`, in ascending order.
/// Use the Sieve of Eratosthenes. It's tested with `limit = 100_000`.
pub fn sieve(limit: usize) -> Vec<usize> {
    todo!()
}

/// The prime factorization of `n` in ascending order, with repeats.
/// `prime_factors(360) == vec![2, 2, 2, 3, 3, 5]`, `prime_factors(1) == vec![]`.
pub fn prime_factors(n: u64) -> Vec<u64> {
    todo!()
}

/// `n!`. Return `None` if the result doesn't fit in a `u128`
/// (that happens at 35!). `factorial(0) == Some(1)`.
pub fn factorial(n: u32) -> Option<u128> {
    todo!()
}
