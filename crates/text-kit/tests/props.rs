//! Property ladder: the laws REQUIREMENTS.md claims, sampled by proptest
//! over arbitrary Unicode inputs (the kani harnesses in `src/verify.rs`
//! verify the same laws exhaustively on bounded symbolic inputs).

#![forbid(unsafe_code)]
// Tests are not hot paths: they assert with panic-backed macros. The
// lib target keeps every deny.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use proptest::prelude::*;
use text_kit::{
    escape_html, percent_decode, percent_encode, slugify, truncate_chars, truncate_ellipsis,
    unescape_html,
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
