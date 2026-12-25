//! `42`, `1.5e-3` and `0xFFu8`

use super::{is_word, prefix};
use crate::Token;

/// What can follow a number to say how it is stored.
const ENDINGS: [&str; 34] = [
    "u", "l", "ul", "lu", "ll", "ull", "llu", "z", "uz", "f", "d", "m", "n", "j", "i", "h", "u8", "u16", "u32", "u64",
    "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f16", "f32", "f64", "f128", "_u8", "_f64",
];

/// The length of the number or word at the start of `rest`.
pub(super) fn number(rest: &str) -> (usize, Option<Token>) {
    let word = prefix(rest, is_word);
    let digits = |text: &str| prefix(text, |c| c.is_ascii_digit() || c == '_');
    let bytes = rest.as_bytes();
    let is_based = word > 2 && bytes[0] == b'0' && matches!(bytes[1], b'x' | b'X' | b'b' | b'B' | b'o' | b'O');
    if is_based {
        let length = 2 + prefix(&rest[2..word], |c| c.is_ascii_hexdigit() || c == '_');
        if length > 2 && is_ending(&rest[length..word]) {
            return (word, Some(Token::Number));
        }
    }
    let whole = digits(rest);
    let mut length = whole;
    if rest[length..].starts_with('.') && rest[length + 1..].starts_with(|c: char| c.is_ascii_digit()) {
        length += 1 + digits(&rest[length + 1..]);
    }
    if let Some(power) = rest[length..].strip_prefix(['e', 'E']) {
        let signed = power.strip_prefix(['+', '-']).unwrap_or(power);
        let count = prefix(signed, |c| c.is_ascii_digit());
        if count > 0 {
            length = rest.len() - signed.len() + count;
        }
    }
    // `3px` is no number.
    for length in [length, whole] {
        let ending = prefix(&rest[length..], is_word);
        if is_ending(&rest[length..length + ending]) {
            return (length + ending, Some(Token::Number));
        }
    }
    (word, None)
}

fn is_ending(text: &str) -> bool {
    text.is_empty() || ENDINGS.contains(&text.to_ascii_lowercase().as_str())
}
