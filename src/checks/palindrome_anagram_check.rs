use super::CheckResult;
use crate::problems::palindrome_anagram_check::{is_anagram, is_palindrome, longest_palindromic_substring};

fn simple_palindromes() -> CheckResult {
    for s in ["racecar", "level", "noon", "a", ""] {
        ensure_eq!(is_palindrome(s), true, "is_palindrome({s:?})");
    }
    Ok(())
}

fn not_palindromes() -> CheckResult {
    for s in ["hello", "ab", "rust", "abca"] {
        ensure_eq!(is_palindrome(s), false, "is_palindrome({s:?})");
    }
    Ok(())
}

fn ignores_case_and_punctuation() -> CheckResult {
    for s in ["A man, a plan, a canal: Panama!", "No 'x' in Nixon", "Was it a car or a cat I saw?", "RaceCar", "!!!"] {
        ensure_eq!(is_palindrome(s), true, "is_palindrome({s:?})");
    }
    Ok(())
}

fn digits_count_too() -> CheckResult {
    ensure_eq!(is_palindrome("12321"), true, "is_palindrome(\"12321\")");
    ensure_eq!(is_palindrome("1a1"), true, "is_palindrome(\"1a1\")");
    ensure_eq!(is_palindrome("123"), false, "is_palindrome(\"123\")");
    Ok(())
}

fn anagrams() -> CheckResult {
    for (a, b) in [("listen", "silent"), ("evil", "vile"), ("Dormitory", "Dirty room"), ("The eyes", "They see!"), ("", "")] {
        ensure_eq!(is_anagram(a, b), true, "is_anagram({a:?}, {b:?})");
    }
    Ok(())
}

fn not_anagrams() -> CheckResult {
    for (a, b) in [("abc", "abd"), ("aab", "abb"), ("abc", "abcd"), ("rat", "car"), ("a", "")] {
        ensure_eq!(is_anagram(a, b), false, "is_anagram({a:?}, {b:?})");
    }
    Ok(())
}

fn longest_palindromic_substrings() -> CheckResult {
    for (s, want) in [
        ("babad", "bab"),
        ("cbbd", "bb"),
        ("a", "a"),
        ("", ""),
        ("abc", "a"),
        ("forgeeksskeegfor", "geeksskeeg"),
        ("Racecar", "aceca"),
    ] {
        ensure_eq!(longest_palindromic_substring(s), want, "longest_palindromic_substring({s:?})");
    }
    Ok(())
}

register!(
    simple_palindromes,
    not_palindromes,
    ignores_case_and_punctuation,
    digits_count_too,
    anagrams,
    not_anagrams,
    longest_palindromic_substrings,
);
