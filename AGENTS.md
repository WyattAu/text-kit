# AGENTS.md

Total text primitives: HTML/XML entity escaping, percent encoding, ASCII slugs, and char-boundary-safe truncation. Absorbs the 16 hand-rolled duplicates the 2026-12-04 survey found across docs-compiler, docs-pipeline, polyfont, shroom-theme, and audiobook (docs/algo-survey-2026-12-04.md, text/web sweep). Leaf crate (L0): zero deps, `no_std` + `alloc`, tier-A lints.

## The contract
- Every public function is total: no panics on any input. Truncation consumes through `chars()`/`char_indices()` and never byte-slices; the escape fns never mutate mid-UTF-8-sequence state. Kani harnesses (`src/verify.rs`) verify the byte-level decision tables exhaustively (the String-content laws are proptest-carried: kani 0.67/CBMC does not converge on String machinery with symbolic content - the REQUIREMENTS.md scope note records the wall and the retired formulations); rerun `make verify` after any table change and update `crates/text-kit/REQUIREMENTS.md`.
- Lossy decoding is strict: `unescape_html` and `percent_decode` return `None` on anything unrecognized (all-or-nothing, never passthrough). Do not soften this; lossy callers wrap with `unwrap_or_else`.
- Do not add dependencies (runtime or estate) and do not grow the entity table beyond the five entities the kit escapes (plus `apos`) without a survey note; this crate is a leaf every repo can adopt.
- Do not weaken inherited lints; `#[allow]` needs a one-line justification.
- Behavior pins: `tests/edges.rs` locks the exact outputs of the replaced originals. Change those tests only alongside the consumer migrations (docs-compiler, docs-pipeline, polyfont, shroom-theme, audiobook).
- CI pins rust-kit@`2ec741bd` (tier a) + kani 0.67.0; the kani job is green iff every harness verifies.
