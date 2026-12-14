//! Property ladder: the laws REQUIREMENTS.md claims, sampled by proptest
//! over arbitrary Unicode inputs (the kani harnesses in `src/verify.rs`
//! verify the same laws exhaustively on bounded symbolic inputs).
//!
//! Native-only: proptest is a native dev-dependency (see Cargo.toml).

#![cfg(not(target_family = "wasm"))]
#![forbid(unsafe_code)]
// Tests are not hot paths: they assert with panic-backed macros. The
// lib target keeps every deny.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use proptest::prelude::*;
use text_kit::{
    escape_html, percent_decode, percent_encode, slugify, slugify_unicode, truncate_bytes,
    truncate_chars, truncate_ellipsis, unescape_html, unescape_html_lossy,
};

/// One printable ASCII char, `%` excluded: legal `percent_encode` safe
/// sets are subsets of this (a `%` in the safe set is the one way the
/// round-trip law can break, per the `percent_encode` contract).
fn safe_char() -> impl Strategy<Value = char> {
    proptest::char::range('\u{20}', '\u{7e}').prop_filter("percent excluded", |c| *c != '%')
}

fn any_safe_set() -> impl Strategy<Value = String> {
    proptest::collection::vec(safe_char(), 0..8).prop_map(|chars| chars.into_iter().collect())
}

/// One ASCII char (0x00..=0x7F), for the ASCII-agreement law.
fn ascii_char() -> impl Strategy<Value = char> {
    proptest::char::range('\u{0}', '\u{7f}')
}

/// One combining mark from the Combining Diacritical Marks block: the
/// range `slugify_unicode` attaches to the preceding kept char.
fn combining_mark() -> impl Strategy<Value = char> {
    proptest::char::range('\u{0300}', '\u{036F}')
}

fn combining_marks() -> impl Strategy<Value = String> {
    proptest::collection::vec(combining_mark(), 0..8).prop_map(|chars| chars.into_iter().collect())
}

/// A mark the crate classifies as a mark (not alphanumeric: U+0345 and
/// U+0363-U+036F are Alphabetic and therefore word chars, like std says).
fn attaching_mark() -> impl Strategy<Value = char> {
    combining_mark().prop_filter("alphanumeric marks are word chars", |c| {
        !c.is_alphanumeric()
    })
}

fn attaching_marks() -> impl Strategy<Value = String> {
    proptest::collection::vec(attaching_mark(), 0..8).prop_map(|chars| chars.into_iter().collect())
}

/// Mirrors the crate's private `is_combining_mark` (the documented range
/// check) so the laws can assert on output shape from outside the crate.
fn is_combining(c: char) -> bool {
    ('\u{0300}'..='\u{036F}').contains(&c)
}

proptest! {
    /// LAW escape-roundtrip: strict unescape inverts escape on every input.
    #[test]
    fn escape_unescape_roundtrip(s in ".*") {
        prop_assert_eq!(unescape_html(&escape_html(&s)), Some(s.clone()));
    }

    /// LAW truncate-totality: never panics (arbitrary unicode, ellipsis,
    /// and budget), never exceeds the char budget, and passes through
    /// input that already fits.
    #[test]
    fn truncate_ellipsis_never_panics_or_exceeds(s in ".*", max in 0usize..24, ellipsis in ".*") {
        let out = truncate_ellipsis(&s, max, &ellipsis);
        prop_assert!(out.chars().count() <= max);
        if s.chars().count() <= max {
            prop_assert_eq!(out, s);
        }
    }

    /// LAW truncate-prefix: `truncate_chars` yields a prefix within budget.
    #[test]
    fn truncate_chars_is_prefix_within_budget(s in ".*", max in 0usize..24) {
        let out = truncate_chars(&s, max);
        prop_assert!(s.starts_with(out));
        prop_assert!(out.chars().count() <= max);
    }

    /// LAW slug-idempotence: slugify is a projection.
    #[test]
    fn slug_idempotent(s in ".*") {
        prop_assert_eq!(slugify(&slugify(&s)), slugify(&s));
    }

    /// LAW slug-unicode-idempotence: the Unicode slug is a projection.
    #[test]
    fn slug_unicode_idempotent(s in ".*") {
        let once = slugify_unicode(&s);
        prop_assert_eq!(slugify_unicode(&once), once);
    }

    /// LAW slug-unicode-shape: only alphanumerics, `-`, and combining
    /// marks; no leading, trailing, or doubled `-`; marks never start a
    /// word; already lowercase.
    #[test]
    fn slug_unicode_shape(s in ".*") {
        let slug = slugify_unicode(&s);
        let mut prev: Option<char> = None;
        for c in slug.chars() {
            prop_assert!(
                c.is_alphanumeric() || c == '-' || is_combining(c),
                "bad char {:?} in {:?}",
                c,
                slug
            );
            if is_combining(c) && !c.is_alphanumeric() {
                prop_assert!(
                    prev.is_some_and(|p| p != '-'),
                    "combining mark starts a word in {:?}",
                    slug
                );
            }
            prev = Some(c);
        }
        prop_assert!(!slug.starts_with('-'));
        prop_assert!(!slug.ends_with('-'));
        prop_assert!(!slug.contains("--"));
        prop_assert_eq!(slug.to_lowercase(), slug);
    }

    /// LAW slug-unicode-leading-marks: leading combining marks are
    /// dropped - they never start a word and never produce a leading `-`.
    /// (Alphanumeric marks are excluded: they are word chars by std.)
    #[test]
    fn slug_unicode_leading_marks_dropped(s in ".*", marks in attaching_marks()) {
        let prefixed = format!("{marks}{s}");
        prop_assert_eq!(slugify_unicode(&prefixed), slugify_unicode(&s));
    }

    /// LAW slug-unicode-marks-attach: a combining mark between kept chars
    /// attaches to the preceding one instead of becoming `-`.
    #[test]
    fn slug_unicode_marks_never_separate(marks in combining_marks()) {
        let s = format!("a{marks}b");
        prop_assert_eq!(slugify_unicode(&s), s.clone());
    }

    /// LAW slug-unicode-ascii-agreement: on ASCII input the Unicode slug
    /// is exactly the byte-stable ASCII fold.
    #[test]
    fn slug_unicode_agrees_with_ascii_on_ascii(s in proptest::collection::vec(ascii_char(), 0..32)) {
        let s: String = s.into_iter().collect();
        prop_assert_eq!(slugify_unicode(&s), slugify(&s));
    }

    /// LAW truncate-bytes-budget: never panics on arbitrary unicode, the
    /// result (ellipsis included) is at most `max_bytes`, and input that
    /// already fits passes through unchanged.
    #[test]
    fn truncate_bytes_is_total_within_budget(s in ".*", max in 0usize..24, ellipsis in ".*") {
        let out = truncate_bytes(&s, max, &ellipsis);
        prop_assert!(out.len() <= max, "out {:?} exceeds {} bytes", out, max);
        if s.len() <= max {
            prop_assert_eq!(out, s);
        }
    }

    /// LAW truncate-bytes-decomposition: when truncation happens the
    /// result is an input prefix followed by an ellipsis prefix.
    #[test]
    fn truncate_bytes_decomposes_as_prefixes(s in ".*", max in 0usize..24, ellipsis in ".*") {
        let out = truncate_bytes(&s, max, &ellipsis);
        let decomposed = (0..=ellipsis.chars().count()).any(|n| {
            let ell: String = ellipsis.chars().take(n).collect();
            out.strip_suffix(ell.as_str())
                .is_some_and(|prefix| s.starts_with(prefix))
        });
        prop_assert!(decomposed, "out {:?} over input {:?} + ellipsis {:?}", out, s, ellipsis);
    }

    /// LAW lossy-roundtrip: lossy decoding inverts escaping exactly.
    #[test]
    fn lossy_unescape_inverts_escape(s in ".*") {
        prop_assert_eq!(unescape_html_lossy(&escape_html(&s)), s.clone());
    }

    /// LAW lossy-agreement: where the strict decoder accepts, the lossy
    /// one returns the same output; and lossy decoding never grows the
    /// input (references either decode shorter or pass through as-is).
    #[test]
    fn lossy_unescape_agrees_with_strict_and_never_grows(s in ".*") {
        if let Some(strict) = unescape_html(&s) {
            prop_assert_eq!(unescape_html_lossy(&s), strict);
        }
        prop_assert!(unescape_html_lossy(&s).len() <= s.len());
    }

    /// LAW percent-roundtrip: for safe sets without `%`, decode inverts
    /// encode exactly - on arbitrary unicode, arbitrary safe sets.
    #[test]
    fn percent_roundtrip(s in ".*", safe in any_safe_set()) {
        prop_assert_eq!(percent_decode(&percent_encode(&s, &safe)), Some(s.clone()));
    }

    /// LAW xml-html-consistency: both flavors agree except the apostrophe.
    #[test]
    fn xml_and_html_agree_off_apostrophe(s in ".*") {
        let html = escape_html(&s);
        let xml = text_kit::escape_xml(&s);
        prop_assert_eq!(html.replace("&#39;", "&apos;"), xml);
    }
}
