# text-kit

Total text primitives for Rust: HTML/XML entity escaping, percent encoding,
ASCII slugging, and char-boundary-safe truncation.

Part of the [WyattAu](https://github.com/WyattAu) `-kit` leaf family.

## Why

Every function is **total**: no panics on any input, including multibyte and
multi-grapheme strings. Truncation never byte-slices — the failure mode a
2026-12 survey found hand-rolled 16× across 5+ repos, with a real panic in the
wild from slicing a multibyte string at a byte offset. Lossy decoding is
strict: `unescape_html` and `percent_decode` return `None` rather than
guessing.

## Contract

- `no_std` + `alloc` (outputs are `String`)
- **Zero runtime dependencies**
- No unsafe; Kani harnesses (`src/verify.rs`) verify the escaping round-trips
- Deterministic: same input, same output, always

## Example

```rust
use text_kit::{escape_html, slugify, truncate_chars, percent_encode};

assert_eq!(escape_html("a<b & c>"), "a&lt;b &amp; c&gt;");
assert_eq!(slugify("Héllo Wörld"), "hello-world");
assert_eq!(truncate_chars("héllo wörld", 6), "héllo …");
```

## Status

First public release; API may evolve before 1.0.

License: Apache-2.0.
