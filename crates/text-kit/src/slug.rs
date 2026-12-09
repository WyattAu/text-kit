//! Slug folding: the ASCII flavor (byte-stable for its consumers) and the
//! Unicode-preserving flavor (docs-core heading anchors).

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

/// Fold a string into a Unicode-preserving slug: characters are
/// lowercased with the full Unicode mapping, Unicode alphanumerics
/// (letters and digits, [`char::is_alphanumeric`]) are kept, everything
/// else becomes `-`, runs of `-` collapse to one, and leading/trailing
/// `-` are trimmed.
///
/// This is the docs-core heading-anchor flavor: non-ASCII letters
/// survive (`É` becomes `é`, not `-`) because anchor ids feed URLs and
/// existing links must stay stable. The ASCII [`slugify`] is unchanged
/// and stays byte-identical for its consumers; on ASCII input the two
/// agree exactly.
///
/// The output contains only alphanumeric chars and `-`, with no
/// leading, trailing, or doubled `-`, and is idempotent:
/// `slugify_unicode(slugify_unicode(x)) == slugify_unicode(x)`.
///
/// ```
/// use text_kit::slugify_unicode;
///
/// assert_eq!(slugify_unicode("Hello, World!"), "hello-world");
/// assert_eq!(slugify_unicode("Émigré"), "émigré");
/// assert_eq!(slugify_unicode("  --Deep--Dive--  "), "deep-dive");
/// assert_eq!(slugify_unicode("!!!"), "");
/// ```
#[must_use]
pub fn slugify_unicode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    // Lowercase first, then classify: a lowercase expansion can contain
    // non-alphanumeric chars (e.g. `İ` -> `i` + combining dot), which fold
    // like any other separator.
    for c in input.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{slugify, slugify_unicode};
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

    #[test]
    fn unicode_keeps_letters_and_folds_the_rest() {
        assert_eq!(slugify_unicode("Émigré"), "émigré".to_string());
        assert_eq!(slugify_unicode("Héllo, Wörld!"), "héllo-wörld".to_string());
        assert_eq!(slugify_unicode("🦞 test 日本"), "test-日本".to_string());
        assert_eq!(slugify_unicode(""), String::new());
        assert_eq!(slugify_unicode("--"), String::new());
    }

    #[test]
    fn unicode_expansions_fold_cleanly() {
        // `İ` lowercases to `i` + combining dot: the dot is a separator,
        // and the result is still a fixed point.
        let once = slugify_unicode("İstanbul");
        assert_eq!(once, "i-stanbul".to_string());
        assert_eq!(slugify_unicode(&once), once);
    }
}
