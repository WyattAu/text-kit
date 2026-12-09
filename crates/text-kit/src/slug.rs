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

/// Combining marks `slugify_unicode` attaches to the preceding kept char.
///
/// This is the Combining Diacritical Marks block only. A zero-dependency
/// `no_std` leaf ships no Unicode tables, so a general Mn/Mc/Me category
/// test is out of scope: the range is a documented approximation, not full
/// combining-mark coverage. Extending it means adding ranges here.
///
/// Applied after the alphanumeric check: a few chars in this block
/// (U+0345, U+0363-U+036F) carry Unicode's Alphabetic property and are
/// therefore alphanumeric - kept as word chars, exactly as the std
/// predicate classifies them. Everything else in the range attaches.
fn is_combining_mark(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

/// Fold a string into a Unicode-preserving slug: characters are
/// lowercased with the full Unicode mapping, Unicode alphanumerics
/// (letters and digits, [`char::is_alphanumeric`]) are kept, combining
/// marks in the Combining Diacritical Marks block (U+0300-U+036F)
/// attach to the preceding kept character, everything else becomes `-`,
/// runs of `-` collapse to one, and leading/trailing `-` are trimmed.
///
/// This is the docs-core heading-anchor flavor: non-ASCII letters
/// survive (`É` becomes `é`, not `-`) because anchor ids feed URLs and
/// existing links must stay stable. Lowercasing can expand one char into
/// several (`İ` becomes `i` + U+0307 combining dot above); the mark
/// attaches to the `i`, so `İstanbul` folds to `i̇stanbul`, never
/// `i-stanbul`. A combining mark never starts a word (leading marks are
/// dropped) and never becomes `-`. The ASCII [`slugify`] is unchanged
/// and stays byte-identical for its consumers; on ASCII input the two
/// agree exactly.
///
/// The output contains only alphanumeric chars, `-`, and combining marks
/// (each mark directly follows a kept char), with no leading, trailing,
/// or doubled `-`, and is idempotent:
/// `slugify_unicode(slugify_unicode(x)) == slugify_unicode(x)`.
///
/// ```
/// use text_kit::slugify_unicode;
///
/// assert_eq!(slugify_unicode("Hello, World!"), "hello-world");
/// assert_eq!(slugify_unicode("Émigré"), "émigré");
/// assert_eq!(slugify_unicode("İstanbul"), "i̇stanbul");
/// assert_eq!(slugify_unicode("  --Deep--Dive--  "), "deep-dive");
/// assert_eq!(slugify_unicode("!!!"), "");
/// ```
#[must_use]
pub fn slugify_unicode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    // Lowercase first, then classify: a lowercase expansion can contain
    // non-alphanumeric chars (e.g. `İ` -> `i` + combining dot above).
    for c in input.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if is_combining_mark(c) {
            // Attach to the preceding kept char: never start a word,
            // never become `-`.
            if !out.is_empty() && !out.ends_with('-') {
                out.push(c);
            }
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
        // `İ` lowercases to `i` + combining dot: the dot attaches to the
        // kept `i` (docs-core's anchor corpus keeps `i̇stanbul`), never a
        // separator, and the result is still a fixed point.
        let once = slugify_unicode("İstanbul");
        assert_eq!(once, "i\u{307}stanbul".to_string());
        assert_eq!(slugify_unicode(&once), once);
    }

    #[test]
    fn combining_marks_attach_but_never_start_or_separate() {
        // Leading marks are dropped (no leading `-`, no word start).
        assert_eq!(slugify_unicode("\u{301}\u{307}abc"), "abc".to_string());
        // A mark after a kept char attaches instead of folding to `-`.
        assert_eq!(slugify_unicode("e\u{301}"), "e\u{301}".to_string());
        // A mark after a separator is dropped, not doubled.
        assert_eq!(slugify_unicode("a \u{301} b"), "a-b".to_string());
        // Non-alphanumeric marks alone produce nothing.
        assert_eq!(slugify_unicode("\u{300}\u{301}"), String::new());
    }
}
