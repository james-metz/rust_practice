//! # Palindromes & Anagrams
//!
//! For `is_palindrome` and `is_anagram`, **ignore case and anything that
//! isn't a letter or digit** (`char::is_alphanumeric`). So
//! `"A man, a plan, a canal: Panama!"` is a palindrome and
//! `"Dormitory"` / `"Dirty room"` are anagrams.

/// Does `s` read the same forwards and backwards? (`""` counts as a palindrome.)
pub fn is_palindrome(s: &str) -> bool {
    todo!()
}

/// Are `a` and `b` made of exactly the same letters/digits, with the same
/// counts? (`"aab"` and `"abb"` are NOT anagrams.)
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

/// Bonus: return the longest substring of `s` that is a palindrome.
/// This one is EXACT: case and punctuation matter, nothing is ignored.
/// If there's a tie, return the one that appears first.
///
/// `"babad"` -> `"bab"`, `"cbbd"` -> `"bb"`, `""` -> `""`
pub fn longest_palindromic_substring(s: &str) -> String {
    todo!()
}
