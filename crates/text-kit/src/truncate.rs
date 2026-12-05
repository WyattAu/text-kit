//! Char-boundary-safe truncation. The input is consumed through
//! `chars()` / `char_indices()` and never byte-sliced, so no input -
//! multibyte, multi-grapheme, or emoji ZWJ sequences - can panic.

use alloc::string::String;
use alloc::string::ToString;

/// Truncate to at most `max_chars` characters, appending `ellipsis` when
/// truncation happens.
///
/// Char-boundary safe by construction: [`String`] is built from
/// `chars()` iterators, never sliced, so this is total on every input
/// (the panic bug this replaces came from byte-slicing). Length law: the
/// result is at most `max_chars` characters, with the ellipsis counted
/// against the budget.
///
/// - Input fits (`input.chars().count() <= max_chars`): returned
///   unchanged, no ellipsis.
/// - Otherwise: the first `max_chars - min(ellipsis_chars, max_chars)`
///   input characters, then at most that many ellipsis characters.
///
/// Edge cases fall out of the law: an ellipsis at least as long as the
/// budget yields the ellipsis prefix alone (the input drops out
/// entirely), and `max_chars == 0` yields the empty string.
///
/// ```
/// use text_kit::truncate_ellipsis;
///
/// assert_eq!(truncate_ellipsis("hello", 5, "..."), "hello");
/// assert_eq!(truncate_ellipsis("hello!", 5, "…"), "hell…");
/// assert_eq!(truncate_ellipsis("héllo→", 4, "..."), "h...");
/// assert_eq!(truncate_ellipsis("hello", 2, "..."), "..");
/// assert_eq!(truncate_ellipsis("hello", 0, "..."), "");
/// ```
#[must_use]
pub fn truncate_ellipsis(input: &str, max_chars: usize, ellipsis: &str) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }
    let ellipsis_chars = ellipsis.chars().count().min(max_chars);
    let keep = max_chars - ellipsis_chars;
    let mut out: String = input.chars().take(keep).collect();
    out.extend(ellipsis.chars().take(ellipsis_chars));
    out
}

/// Truncate to at most `max_chars` characters: a prefix of the input,
/// sliced only at a `char_indices` boundary (never mid-UTF-8-sequence).
/// Input that already fits is returned unchanged; `max_chars == 0`
/// yields `""`.
///
/// ```
/// use text_kit::truncate_chars;
///
/// assert_eq!(truncate_chars("héllo", 3), "hél");
/// assert_eq!(truncate_chars("héllo", 9), "héllo");
/// assert_eq!(truncate_chars("héllo", 0), "");
/// ```
#[must_use]
pub fn truncate_chars(input: &str, max_chars: usize) -> &str {
    match input.char_indices().nth(max_chars) {
        // `idx` is the byte offset of the max_chars-th char boundary by
        // construction; `get` keeps the slice total regardless.
        Some((idx, _)) => input.get(..idx).unwrap_or(input),
        None => input,
    }
}

#[cfg(test)]
mod tests {
    use super::{truncate_chars, truncate_ellipsis};
    use alloc::string::{String, ToString};

    #[test]
    fn boundary_safety_on_multibyte() {
        // 5 chars, 11 bytes: any naive byte slice at 4 would panic.
        let s = "aé→🦞b";
        assert_eq!(truncate_chars(s, 4), "aé→🦞".to_string());
        assert_eq!(truncate_chars(s, 5), s);
        assert_eq!(truncate_ellipsis(s, 4, "..."), "a...".to_string());
        assert_eq!(truncate_ellipsis(s, 4, "…"), "aé→…".to_string());
        assert_eq!(truncate_ellipsis(s, 5, ""), s.to_string());
    }

    #[test]
    fn ellipsis_counts_against_budget() {
        assert_eq!(truncate_ellipsis("hello!", 5, "…"), "hell…".to_string());
        assert_eq!(truncate_ellipsis("hello!", 5, "..."), "he...".to_string());
    }

    #[test]
    fn oversize_ellipsis_drops_the_input() {
        assert_eq!(truncate_ellipsis("hello", 2, "..."), "..".to_string());
        assert_eq!(truncate_ellipsis("hello", 0, "..."), String::new());
    }
}
