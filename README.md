# text-kit

Total text primitives: HTML/XML entity escaping, percent encoding, ASCII slugs, and char-boundary-safe truncation. The 2026-12-04 survey found this functionality hand-rolled 16x across 5+ repos (docs-compiler, docs-pipeline, polyfont, shroom-theme, audiobook), including a real panic in the wild from byte-slicing multibyte strings; this kit is the one implementation every repo can adopt.

## Rigor contract

- **Total**: no function panics on any input. Truncation consumes through `chars()`/`char_indices()` and never byte-slices; `truncate_ellipsis` counts the ellipsis against the char budget.
- **Strict where lossy**: `unescape_html` (the five kit entities plus `&#NN;`/`&#xHH;`) and `percent_decode` return `None` on anything unrecognized - all-or-nothing, never passthrough. `unescape_html_lossy` is the documented passthrough variant: known entities decode, unknown/malformed references keep their literal text.
- **Zero deps**: `no_std` + `alloc`, no unsafe, tier-A lints (pedantic clippy `-D warnings`, `unsafe_code`/`missing_docs` denied, panics denied).
- **Verified**: proptest laws over arbitrary Unicode (escape/unescape roundtrip, truncate never panics, slug idempotence, percent roundtrip), unit pins of the replaced originals' exact outputs, and kani harnesses verifying the byte-level decision tables exhaustively over the full `u8` domain (`crates/text-kit/REQUIREMENTS.md` records verdicts and the kani/CBMC scope note).
- **Compat**: unit tests pin the exact outputs of the replaced originals (docs-compiler 3-entity escape and route percent-decode, docs-pipeline 4/5-entity escape + entity decode, polyfont/shroom-theme slug semantics), so migration is behavior-compatible.

## API (v0.2.0)

| Function | Law |
|---|---|
| `escape_html(&str) -> String` | 5 entities: `&amp;` `&lt;` `&gt;` `&quot;` `&#39;` |
| `unescape_html(&str) -> Option<String>` | strict: unknown/malformed entity = `None`, all-or-nothing |
| `unescape_html_lossy(&str) -> String` | known entities decode; unknown/malformed references keep their literal text |
| `escape_xml(&str) -> String` | 5 XML predefined entities; apostrophe = `&apos;` (attribute-safe) |
| `percent_encode(&str, &str) -> String` | RFC 3986 unreserved + caller safe set, uppercase hex |
| `percent_decode(&str) -> Option<String>` | `None` on bad `%` sequences or invalid UTF-8; `+` is literal |
| `slugify(&str) -> String` | ASCII fold, non-alnum to `-`, collapse, trim; idempotent |
| `slugify_unicode(&str) -> String` | Unicode-preserving fold (docs-core anchors); agrees with `slugify` on ASCII |
| `truncate_ellipsis(&str, usize, &str) -> String` | result <= `max_chars` chars, ellipsis counted in budget |
| `truncate_bytes(&str, usize, &str) -> String` | result <= `max_bytes` bytes, never splits a char, ellipsis counted |
| `truncate_chars(&str, usize) -> &str` | boundary-safe prefix |

## Gates

`make ci` = fmt-check, clippy `-D warnings` (all features, all targets), build, nextest, `cargo kani`. CI runs the pinned estate rust-kit workflow (tier a: coverage >= 90%, miri, iai counters, machete) plus the kani job (0.67.0, the version the REQUIREMENTS.md verdicts were recorded with).

Status: v0.2.0 (2026-12-09, additive: Unicode slug, byte-budget truncate, lossy unescape). License: Apache-2.0.
