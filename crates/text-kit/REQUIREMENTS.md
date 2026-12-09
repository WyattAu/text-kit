# REQUIREMENTS.md - text-kit

Proof tiers for the text primitives. The crate's contract - totality (no
panics on any input, char-boundary safety included), strict decoding
(`None`, never passthrough) with a documented lossy variant, and the
escape/decode inverse relationship - is claimed at the tiers below; this
file lists the evidence per tier (A3 acceptance).

## Property tier (`tests/props.rs`, sampled)

Run in CI by the rust-kit quality job. Arbitrary Unicode inputs. This
tier carries the string-content laws (see the kani scope note below for
why most of them live here and not in the model-checking tier).

| Law | Property |
|---|---|
| escape-roundtrip | `unescape_html(escape_html(x)) == Some(x)` for every `x` |
| truncate-totality | `truncate_ellipsis`/`truncate_chars` never panic on arbitrary unicode/ellipsis/budget; results within char budget; `truncate_chars` is a prefix |
| truncate-bytes-budget | `truncate_bytes` never panics on arbitrary unicode/ellipsis/budget; result including ellipsis <= `max_bytes`; passthrough when the input fits |
| truncate-bytes-decomposition | when truncation happens, the result is an input prefix followed by an ellipsis prefix |
| slug-idempotence | `slugify(slugify(x)) == slugify(x)` |
| slug-unicode-idempotence | `slugify_unicode(slugify_unicode(x)) == slugify_unicode(x)` |
| slug-unicode-shape | output is alphanumeric, `-`, or combining-mark only; no leading/trailing/doubled `-`; a non-alphanumeric mark never starts a word; already lowercase |
| slug-unicode-leading-marks | leading non-alphanumeric combining marks are dropped (never start a word, never a leading `-`) |
| slug-unicode-marks-attach | a combining mark between kept chars attaches instead of becoming `-` |
| slug-unicode-ascii-agreement | on ASCII `x`, `slugify_unicode(x) == slugify(x)` |
| lossy-roundtrip | `unescape_html_lossy(escape_html(x)) == x` |
| lossy-agreement | where `unescape_html(x)` is `Some`, lossy returns the same; lossy never grows the input |
| percent-roundtrip | `percent_decode(percent_encode(x, safe)) == Some(x)` for safe sets without `%` |
| xml-html-consistency | `escape_html`/`escape_xml` agree off the apostrophe flavor |

## Compat tier (`tests/edges.rs`, pins the replaced originals)

| Pin | Original |
|---|---|
| `ports_docs_pipeline_embeds_escape` | docs-pipeline embeds.rs 4-entity escape (fixture from its unit test) |
| `ports_docs_pipeline_markdown_escape_and_decode` | docs-pipeline markdown.rs 5-entity escape + decode list |
| `ports_docs_pipeline_lossy_decode` | docs-pipeline syntax.rs html_decode (strict decode + `unwrap_or_else` fallback; lossy policy beside it) |
| `ports_docs_compiler_escape_superset` | docs-compiler directives.rs 3-entity escape (kit is identical minus the two extra entities) |
| `ports_docs_compiler_route_percent_decode` | docs-compiler serve.rs percent_decode (None on malformed/non-UTF-8, literal `+`) |
| `ports_slug_semantics` | polyfont / shroom-theme slug fold |
| `ports_docs_core_unicode_slug` | docs-core render.rs heading-anchor slug (Unicode letters preserved; the `"heading"` fallback stays at the call site) |
| `ports_audiobook_byte_truncate` | audiobook-core sidecar.rs / audiobook-conformance truncate byte-budget cases |

## Model-checking tier (kani, `src/verify.rs`)

Scope note (the alloc-kit convergence precedent): kani 0.67's CBMC
backend does not converge on String machinery with symbolic *lengths*.
Formulations attempted and retired here: symbolic chars over the full
char domain, ASCII-bounded 1-char, 2-byte-UTF-8-bounded 2-3 char, and
concrete witnesses with only a symbolic budget for the *scan-heavy*
functions (`truncate_ellipsis`/`chars().count()` style) - each symexed
past a 900 s window (`do_count_chars`/`run_utf8_validation` unrolled to
the unwind bound; symbolic-length buffers unroll every scan loop). CBMC
convergence limitation, not a crate defect.

`truncate_bytes` is the exception that converges (P5/P6): its input
length is concrete and it never counts chars, so only the budget
arithmetic (P5) or the content within a fixed length (P6) is symbolic.
The byte-level decision tables that drive the scanners are claimed
loop-free over the full `u8` domain, and the remaining String-content
laws are carried by the property tier above. Verified with cargo-kani
0.67.0 on 2026-12-09; rerun via `cargo kani --all-features` from the
crate directory.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | `hex_val` is exactly the case-insensitive ASCII hex table (None off-table, per-class values, case-pair parity) over the full `u8` domain | `hex_val_is_the_ascii_hex_table` | VERIFIED (117 checks, 0 failed) |
| P2 | `hex_digit` is exactly the uppercase nibble table including the documented `?` fallback; renders invert under `hex_val` | `hex_digit_is_the_uppercase_nibble_table` | VERIFIED |
| P3 | Decode arithmetic `high*16 + low` is overflow-free in checked form and exact for every hex digit pair (well-formed escapes are never refused) | `decode_arithmetic_is_overflow_free` | VERIFIED |
| P4 | `is_unreserved` is exactly the RFC 3986 unreserved set over the full `u8` domain | `is_unreserved_is_the_rfc3986_set` | VERIFIED |
| P5 | `truncate_bytes` is total and within budget on a concrete multibyte input with a symbolic byte budget | `truncate_bytes_is_total_within_budget` | VERIFIED (513 checks, 0 failed, 7 unreachable; 10.6 s) |
| P6 | `truncate_bytes` is total on symbolic UTF-8 content (4-byte array via `from_utf8`) with a symbolic byte budget | `truncate_bytes_on_symbolic_bytes_is_total` | VERIFIED (640 checks, 0 failed, 13 unreachable; 78.0 s) |

6 harnesses, 0 failures, ~92 s total.

## Lean tier

Not claimed. The properties are table lookup and bounded arithmetic
where the kani exhaustive pass is direct evidence, plus scanner folds
where proptest sampling is the available ladder. Claim a Lean statement
only if a cross-crate theorem (e.g. XSS-freedom of a composed docs
pipeline) needs it.
