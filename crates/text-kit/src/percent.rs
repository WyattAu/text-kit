//! RFC 3986 percent-encoding and strict decoding.

use alloc::string::String;
use alloc::vec::Vec;

/// Is this byte RFC 3986 "unreserved" (`ALPHA / DIGIT / "-" / "." /
/// "_" / "~"`): legal anywhere, never percent-encoded.
///
/// `pub(crate)` for the kani harnesses (`src/verify.rs` verifies the
/// classification exhaustively over the full `u8` domain).
pub(crate) fn is_unreserved(byte: u8) -> bool {
    matches!(
        byte,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
    )
}

/// One 4-bit nibble to its uppercase ASCII hex char. Callers pass only
/// masked nibbles (`byte >> 4`, `byte & 0x0F`), which the first two arms
/// cover completely; the third arm keeps the function total over `u8`
/// with no panic path (and would show up loudly as `%??` in output).
pub(crate) fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => char::from(b'0' + nibble),
        10..=15 => char::from(b'A' + (nibble - 10)),
        _ => '?',
    }
}

/// Percent-encode bytes that are neither RFC 3986 unreserved characters
/// (`A-Z a-z 0-9 - . _ ~`) nor members of the caller-supplied `safe`
/// set. Encoded bytes use uppercase hex (`%2F`).
///
/// Encoding is byte-wise, so multibyte UTF-8 sequences split into their
/// `%XX` parts and reassemble exactly under [`percent_decode`]. The
/// `safe` set is ASCII characters passed through verbatim (duplicates
/// harmless; non-ASCII members are ignored and still encoded). Only pass
/// characters legal in the target component - RFC 3986 `pchar` for path
/// segments, e.g. `/` when encoding a whole path - because the safe set
/// is the caller's contract with the consumer of the output. Never put
/// `%` in `safe`: that yields output `percent_decode` cannot always
/// invert.
///
/// ```
/// use text_kit::percent_encode;
///
/// assert_eq!(percent_encode("a b/c", "/"), "a%20b/c");
/// assert_eq!(percent_encode("100% pure", ""), "100%25%20pure");
/// assert_eq!(percent_encode("héllo", ""), "h%C3%A9llo");
/// ```
#[must_use]
pub fn percent_encode(input: &str, safe: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &byte in input.as_bytes() {
        if is_unreserved(byte) || (byte.is_ascii() && safe.as_bytes().contains(&byte)) {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(hex_digit(byte >> 4));
            out.push(hex_digit(byte & 0x0F));
        }
    }
    out
}

/// Decode `%XX` escapes into bytes, then validate UTF-8.
///
/// Strict and total: a `%` not followed by two hex digits, and byte
/// sequences that are not valid UTF-8, return `None`. This is the exact
/// behavior the docs-compiler route resolver relies on (a malformed or
/// ambiguous path resolves to nothing) and it never panics. `+` is a
/// literal plus, not a space (that translation belongs to
/// `application/x-www-form-urlencoded`, not RFC 3986).
///
/// ```
/// use text_kit::percent_decode;
///
/// assert_eq!(percent_decode("a%20b"), Some("a b".to_string()));
/// assert_eq!(percent_decode("%2Fetc"), Some("/etc".to_string()));
/// assert_eq!(percent_decode("a+b"), Some("a+b".to_string()));
/// assert_eq!(percent_decode("%2"), None);
/// assert_eq!(percent_decode("%GG"), None);
/// assert_eq!(percent_decode("%C3%A9"), Some("é".to_string()));
/// assert_eq!(percent_decode("%C3"), None); // lone lead byte: not UTF-8
/// assert_eq!(percent_decode("%FF"), None); // 0xFF is never valid UTF-8
/// ```
#[must_use]
pub fn percent_decode(input: &str) -> Option<String> {
    let mut out = Vec::with_capacity(input.len());
    let mut bytes = input.bytes();
    while let Some(byte) = bytes.next() {
        let value = if byte == b'%' {
            let high = hex_val(bytes.next()?)?;
            let low = hex_val(bytes.next()?)?;
            high.checked_mul(16)?.checked_add(low)?
        } else {
            byte
        };
        out.push(value);
    }
    String::from_utf8(out).ok()
}

/// ASCII hex digit (either case) to its value, or `None`.
pub(crate) fn hex_val(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{percent_decode, percent_encode};
    use alloc::string::ToString;

    #[test]
    fn roundtrip_with_empty_safe_set() {
        let input = "all the things: /?#&é🦞~.-_";
        let encoded = percent_encode(input, "");
        assert_eq!(percent_decode(&encoded), Some(input.to_string()));
    }

    #[test]
    fn roundtrip_with_path_safe_set() {
        let input = "/docs/algo survey 2026/section two.html";
        assert_eq!(
            percent_decode(&percent_encode(input, "/")),
            Some(input.to_string())
        );
    }

    #[test]
    fn safe_set_only_gates_ascii() {
        // A non-ASCII "safe" member is ignored: é is still encoded.
        assert_eq!(percent_encode("é", "é"), "%C3%A9".to_string());
    }

    #[test]
    fn malformed_percent_sequences() {
        assert_eq!(percent_decode("%"), None);
        assert_eq!(percent_decode("trail%2"), None);
        assert_eq!(percent_decode("%2%20"), None);
    }
}
