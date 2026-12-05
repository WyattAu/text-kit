//! Total text primitives: HTML/XML entity escaping, percent encoding,
//! ASCII slugging, and char-boundary-safe truncation.
//!
//! Every function is total: no panics on any input, including multibyte
//! and multi-grapheme strings. Truncation never byte-slices (the failure
//! mode the 2026-12-04 survey found hand-rolled 16x across 5+ repos, with
//! a real panic in the wild from slicing a multibyte string at a byte
//! offset). Lossy decoding is strict: [`unescape_html`] and
//! [`percent_decode`] return [`Option::None`] rather than guessing.
//!
//! Contract: `no_std` + `alloc` (outputs are [`String`]), zero runtime
//! dependencies, no unsafe. Kani harnesses (`src/verify.rs`) verify the
//! byte-level decision tables exhaustively over the full `u8` domain
//! (the String-content laws are proptest-carried; see REQUIREMENTS.md
//! for the scope note); property tests sample the content laws; unit
//! tests pin the hand-rolled originals' exact outputs.
//!
//! ```
//! use text_kit::{escape_html, slugify, truncate_chars, truncate_ellipsis};
//!
//! assert_eq!(escape_html("a & b"), "a &amp; b");
//! assert_eq!(slugify("Hello, World!"), "hello-world");
//! assert_eq!(truncate_chars("héllo→", 3), "hél");
//! assert_eq!(truncate_ellipsis("hello!", 5, "…"), "hell…");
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
pub use slug::slugify;
pub use truncate::{truncate_chars, truncate_ellipsis};
pub use unescape::unescape_html;

#[cfg(kani)]
mod verify;
