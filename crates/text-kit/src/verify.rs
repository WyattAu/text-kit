//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! Scope (the alloc-kit convergence precedent - read before editing):
//! kani 0.67's CBMC backend does not converge on String machinery with
//! any symbolic content. Formulations attempted here and retired:
//! symbolic chars over the full char domain, ASCII-bounded 1-char,
//! 2-byte-UTF-8-bounded 2-3 char, and concrete witnesses with only a
//! symbolic budget - every one symexed past a 900 s window with
//! `do_count_chars`/`run_utf8_validation` unrolled to the unwind bound,
//! because one symbolic char already makes byte and char length
//! symbolic, and symbolic-length buffers unroll every scan loop. This
//! is a CBMC convergence limitation, not a crate defect; the retired
//! formulations are preserved in REQUIREMENTS.md for whoever revisits
//! with a string-capable engine.
//!
//! What IS claimed here: the byte-level decision tables, loop-free
//! integer harnesses over the FULL `u8` domain (exhaustive, not
//! sampled):
//! - P1: `hex_val` is exactly the case-insensitive ASCII hex table.
//! - P2: `hex_digit` is exactly the uppercase nibble table (with the
//!   documented `?` fallback for non-nibbles).
//! - P3: the decode arithmetic `high * 16 + low` cannot overflow in
//!   checked form for any hex digit pair.
//! - P4: `is_unreserved` is exactly the RFC 3986 unreserved set.
//!
//! The String-content laws (escape/unescape round-trip, truncate budget
//! and boundary safety, percent round-trip, slug idempotence) are NOT
//! claimed at this tier; they are carried by the proptest tier
//! (`tests/props.rs`, arbitrary Unicode sampling) and pinned concretely
//! against the replaced originals in `tests/edges.rs`. Verified with
//! cargo-kani 0.67.0; rerun via `cargo kani --all-features` from the
//! crate directory.

#![allow(dead_code)]

use crate::percent::{hex_digit, hex_val, is_unreserved};

/// P1: `hex_val` is exactly the case-insensitive ASCII hex table over
/// the full `u8` domain: `Some` iff the byte is a hex digit, with the
/// documented per-class values, and case pairs decode identically.
#[kani::proof]
fn hex_val_is_the_ascii_hex_table() {
    let byte: u8 = kani::any();
    let decoded = hex_val(byte);
    match byte {
        b'0'..=b'9' => assert_eq!(decoded, Some(byte - b'0')),
        b'a'..=b'f' => assert_eq!(decoded, Some(byte - b'a' + 10)),
        b'A'..=b'F' => assert_eq!(decoded, Some(byte - b'A' + 10)),
        _ => assert_eq!(decoded, None, "non-hex bytes decode to None"),
    }
    // Case pairs decode to the same value (exhaustive on both letters).
    if byte.is_ascii_alphabetic() {
        let lower = byte.to_ascii_lowercase();
        let upper = byte.to_ascii_uppercase();
        if hex_val(lower).is_some() {
            assert_eq!(hex_val(lower), hex_val(upper), "case pair parity");
        }
    }
}

/// P2: `hex_digit` is exactly the uppercase nibble table over the full
/// `u8` domain, including the documented `?` fallback for non-nibbles.
#[kani::proof]
fn hex_digit_is_the_uppercase_nibble_table() {
    let nibble: u8 = kani::any();
    let rendered = hex_digit(nibble);
    match nibble {
        0..=9 => assert_eq!(rendered, char::from(b'0' + nibble)),
        10..=15 => assert_eq!(rendered, char::from(b'A' + (nibble - 10))),
        _ => assert_eq!(rendered, '?', "non-nibble fallback is documented"),
    }
    // Round-trip: every nibble renders to a char `hex_val` inverts.
    if nibble <= 15 {
        let ascii = if nibble <= 9 {
            b'0' + nibble
        } else {
            b'A' + nibble - 10
        };
        assert_eq!(hex_val(ascii), Some(nibble));
        assert_eq!(rendered, char::from(ascii));
    }
}

/// P3: the decode arithmetic is overflow-free: for any hex digit pair,
/// `high.checked_mul(16).checked_add(low)` is `Some` and equals the
/// arithmetic value (the checked path in `percent_decode` never refuses
/// a well-formed escape).
#[kani::proof]
fn decode_arithmetic_is_overflow_free() {
    let high: u8 = kani::any();
    let low: u8 = kani::any();
    kani::assume(hex_val(high).is_some());
    kani::assume(hex_val(low).is_some());
    let h = hex_val(high).unwrap_or(0);
    let l = hex_val(low).unwrap_or(0);
    let composed = h.checked_mul(16).and_then(|v| v.checked_add(l));
    assert!(composed.is_some(), "hex pair must never overflow");
    assert_eq!(composed, Some(h * 16 + l), "checked math must be exact");
}

/// P4: `is_unreserved` is exactly the RFC 3986 unreserved set
/// (`ALPHA / DIGIT / "-" / "." / "_" / "~"`) over the full `u8` domain.
#[kani::proof]
fn is_unreserved_is_the_rfc3986_set() {
    let byte: u8 = kani::any();
    let expected = matches!(
        byte,
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
    );
    assert_eq!(
        is_unreserved(byte),
        expected,
        "classification must be exact"
    );
}
