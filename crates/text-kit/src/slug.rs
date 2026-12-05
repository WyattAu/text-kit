//! ASCII slug folding: the one canonical slug algorithm for the estate.

use alloc::string::String;

/// Fold a string into an ASCII slug: lowercase ASCII alphanumerics are
/// kept (lowercased), every other character (non-ASCII letters included)
/// becomes `-`, runs of `-` collapse to one, and leading/trailing `-` are
/// trimmed. The result matches `[a-z0-9]+(-[a-z0-9]+)*` or is empty.
///
/// Deliberately ASCII-only: a zero-dependency `no_std` leaf ships no
/// Unicode case tables or normalization forms, so non-ASCII letters fold
/// to `-` rather than transliterating (callers with Unicode slugs to
/// preserve should fold upstream). The function is idempotent:
/// `slugify(slugify(x)) == slugify(x)`.
///
/// ```
/// use text_kit::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugify("  already--slugged  "), "already-slugged");
/// assert_eq!(slugify("ABC def 123"), "abc-def-123");
/// assert_eq!(slugify("héllo→"), "h-llo");
/// assert_eq!(slugify("!!!"), "");
/// ```
#[must_use]
pub fn slugify(input: &str) -> String {
    // Pass 1: the fold. Every char becomes [a-z0-9] or '-'.
    let folded: String = input
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    // Pass 2: trim leading, collapse runs, on the way in; the trailing
    // trim happens after (runs are already collapsed, so at most one).
    let mut out = String::with_capacity(folded.len());
    for c in folded.chars() {
        if c == '-' && (out.is_empty() || out.ends_with('-')) {
            continue;
        }
        out.push(c);
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::slugify;
    use alloc::string::{String, ToString};

    #[test]
    fn fold_collapse_trim() {
        assert_eq!(slugify("--deep--dive--"), "deep-dive".to_string());
        assert_eq!(slugify("mixed   sp\taces"), "mixed-sp-aces".to_string());
        assert_eq!(slugify("emoji 🦞 test"), "emoji-test".to_string());
    }

    #[test]
    fn already_slugged_is_fixed_point() {
        for slug in ["hello-world", "abc-123", "a", ""] {
            assert_eq!(slugify(slug), slug.to_string());
        }
    }

    #[test]
    fn empty_and_symbol_only_inputs() {
        assert_eq!(slugify(""), String::new());
        assert_eq!(slugify("!!!"), String::new());
        assert_eq!(slugify("   "), String::new());
    }
}
