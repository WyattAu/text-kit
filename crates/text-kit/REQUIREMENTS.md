# REQUIREMENTS.md - text-kit

Proof tiers for the text primitives. The crate's contract - totality (no
panics on any input, char-boundary safety included), strict lossy
decoding (`None`, never passthrough), and the escape/decode inverse
relationship - is claimed at the tiers below; this file lists the
evidence per tier (A3 acceptance).

## Property tier (`tests/props.rs`, sampled)

Run in CI by the rust-kit quality job. Arbitrary Unicode inputs. This
tier carries the string-content laws (see the kani scope note below for
why they live here and not in the model-checking tier).

| Law | Property |
|---|---|
| escape-roundtrip | `unescape_html(escape_html(x)) == Some(x)` for every `x` |
| truncate-totality | `truncate_ellipsis`/`truncate_chars` never panic on arbitrary unicode/ellipsis/budget; results within char budget; `truncate_chars` is a prefix |
| slug-idempotence | `slugify(slugify(x)) == slugify(x)` |
| percent-roundtrip | `percent_decode(percent_encode(x, safe)) == Some(x)` for safe sets without `%` |
| xml-html-consistency | `escape_html`/`escape_xml` agree off the apostrophe flavor |

## Compat tier (`tests/edges.rs`, pins the replaced originals)

| Pin | Original |
|---|---|
| `ports_docs_pipeline_embeds_escape` | docs-pipeline embeds.rs 4-entity escape (fixture from its unit test) |
| `ports_docs_pipeline_markdown_escape_and_decode` | docs-pipeline markdown.rs 5-entity escape + decode list |
| `ports_docs_compiler_escape_superset` | docs-compiler directives.rs 3-entity escape (kit is identical minus the two extra entities) |
| `ports_docs_compiler_route_percent_decode` | docs-compiler serve.rs percent_decode (None on malformed/non-UTF-8, literal `+`) |
| `ports_slug_semantics` | polyfont / shroom-theme slug fold |

## Model-checking tier (kani, `src/verify.rs`)

Scope note (the alloc-kit convergence precedent): kani 0.67's CBMC
backend does not converge on String machinery with any symbolic
content. Formulations attempted and retired here: symbolic chars over
the full domain, ASCII-bounded 1-char, 2-byte-UTF-8-bounded 2-3 char,
and concrete witnesses with a symbolic budget - each symexed past a 900
s window (`do_count_chars`/`run_utf8_validation` unrolled to the unwind
bound; one symbolic char makes byte and char length symbolic, and
symbolic-length buffers unroll every scan loop). CBMC convergence
limitation, not a crate defect. The byte-level decision tables that
drive the scanners ARE claimed - loop-free harnesses, exhaustive over
the full `u8` domain - and the String-content laws are carried by the
property tier above. Verified with cargo-kani 0.67.0 on 2026-12-05;
rerun via `cargo kani --all-features` from the crate directory.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | `hex_val` is exactly the case-insensitive ASCII hex table (None off-table, per-class values, case-pair parity) over the full `u8` domain | `hex_val_is_the_ascii_hex_table` | VERIFIED (117 checks, 0 failed) |
| P2 | `hex_digit` is exactly the uppercase nibble table including the documented `?` fallback; renders invert under `hex_val` | `hex_digit_is_the_uppercase_nibble_table` | VERIFIED |
| P3 | Decode arithmetic `high*16 + low` is overflow-free in checked form and exact for every hex digit pair (well-formed escapes are never refused) | `decode_arithmetic_is_overflow_free` | VERIFIED |
| P4 | `is_unreserved` is exactly the RFC 3986 unreserved set over the full `u8` domain | `is_unreserved_is_the_rfc3986_set` | VERIFIED |

4 harnesses, 0 failures, 0.38 s total.

## Lean tier

Not claimed. The properties are table lookup and bounded arithmetic
where the kani exhaustive pass is direct evidence, plus scanner folds
where proptest sampling is the available ladder. Claim a Lean statement
only if a cross-crate theorem (e.g. XSS-freedom of a composed docs
pipeline) needs it.
