//! Total text primitives: HTML/XML entity escaping, percent encoding,
//! slugging (ASCII and Unicode-preserving), and char-boundary-safe
//! truncation (char- and byte-budgeted).
//!
//! Every function is total: no panics on any input, including multibyte
//! and multi-grapheme strings. Truncation never byte-slices (the failure
//! mode the 2026-12-04 survey found hand-rolled 16x across 5+ repos, with
//! a real panic in the wild from slicing a multibyte string at a byte
//! offset). Strict decoding is the default: [`unescape_html`] and
//! [`percent_decode`] return [`Option::None`] rather than guessing;
//! [`unescape_html_lossy`] is the documented passthrough variant for the
//! decode sites that used to wrap the strict one in `unwrap_or_else`.
//!
//! Contract: `no_std` + `alloc` (outputs are [`String`]), zero runtime
//! dependencies, no unsafe. Kani harnesses (`src/verify.rs`) verify the
//! byte-level decision tables exhaustively over the full `u8` domain
//! (the String-content laws are proptest-carried; see REQUIREMENTS.md
//! for the scope note); property tests sample the content laws; unit
//! tests pin the hand-rolled originals' exact outputs.
//!
//! ```
//! use text_kit::{
//!     escape_html, slugify, slugify_unicode, truncate_bytes, truncate_chars,
//!     truncate_ellipsis,
//! };
//!
//! assert_eq!(escape_html("a & b"), "a &amp; b");
//! assert_eq!(slugify("Hello, World!"), "hello-world");
//! assert_eq!(slugify_unicode("Émigré"), "émigré");
//! assert_eq!(truncate_chars("héllo→", 3), "hél");
//! assert_eq!(truncate_ellipsis("hello!", 5, "…"), "hell…");
//! assert_eq!(truncate_bytes("hello!", 5, "…"), "he…");
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod escape;
mod percent;
mod slug;
mod truncate;
mod unescape;

pub use escape::{escape_html, escape_xml};
pub use percent::{percent_decode, percent_encode};
pub use slug::{slugify, slugify_unicode};
pub use truncate::{truncate_bytes, truncate_chars, truncate_ellipsis};
pub use unescape::{unescape_html, unescape_html_lossy};

#[cfg(kani)]
mod verify;
