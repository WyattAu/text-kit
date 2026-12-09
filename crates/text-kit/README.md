# text-kit

Total text primitives for Rust: HTML/XML entity escaping, percent encoding,
slugging (ASCII and Unicode-preserving), and char-boundary-safe truncation
(char- and byte-budgeted).

Part of the [WyattAu](https://github.com/WyattAu) `-kit` leaf family.

## Why

Every function is **total**: no panics on any input, including multibyte and
multi-grapheme strings. Truncation never byte-slices — the failure mode a
2026-12 survey found hand-rolled 16× across 5+ repos, with a real panic in the
wild from slicing a multibyte string at a byte offset. Decoding is strict by
default: `unescape_html` and `percent_decode` return `None` rather than
guessing; `unescape_html_lossy` is the documented passthrough variant for the
decode sites that used to wrap the strict one in `unwrap_or_else`.

## Contract

- `no_std` + `alloc` (outputs are `String`)
- **Zero runtime dependencies**
- No unsafe; total by construction, with proptest laws and Kani harnesses
- Deterministic: same input, same output, always

## Example

```rust
use text_kit::{escape_html, slugify, slugify_unicode, truncate_bytes, truncate_chars};

assert_eq!(escape_html("a<b & c>"), "a&lt;b &amp; c&gt;");
assert_eq!(slugify("Héllo Wörld"), "h-llo-w-rld");
assert_eq!(slugify_unicode("Héllo Wörld"), "héllo-wörld");
assert_eq!(truncate_chars("héllo wörld", 6), "héllo ");
assert_eq!(truncate_bytes("héllo wörld", 5, "…"), "h…");
```

## Status

0.2.0: additive release (Unicode slug, byte-budget truncation, lossy
unescape). API may evolve before 1.0.

License: Apache-2.0.
