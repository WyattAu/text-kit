# Changelog

All notable changes to text-kit. Format: Keep a Changelog; versioning: semver.

## [0.2.1] - 2026-12-09

### Fixed

- `slugify_unicode`: combining marks in the Combining Diacritical Marks block (U+0300-U+036F) now attach to the preceding kept character instead of folding to `-`. Lowercasing `İ` expands to `i` + U+0307, so `"İstanbul"` is now `"i̇stanbul"` (matching docs-core's heading anchors) instead of `"i-stanbul"`. Leading marks are dropped and a mark never starts a word or produces `-`. Full Mn/Mc/Me coverage would need a Unicode table and is out of scope for this zero-dependency crate (the range check is documented on the function). Laws added: leading-marks-dropped, marks-attach, shape extended to marks.

## [0.2.0] - 2026-12-09

### Added

- `slugify_unicode`: Unicode-preserving slug fold (docs-core heading-anchor flavor): full Unicode lowercase, `char::is_alphanumeric` kept, everything else to `-`, collapse, trim. The ASCII `slugify` is unchanged and byte-identical; the two agree on ASCII input.
- `truncate_bytes`: byte-budgeted truncation, boundary-safe by construction; the result including the ellipsis is at most `max_bytes` and never splits a UTF-8 sequence.
- `unescape_html_lossy`: lossy entity decoding for the decode sites that wrapped strict `unescape_html` in `unwrap_or_else` - known entities decode, unknown named and malformed numeric references keep their literal text (exact policy documented on the function).
- Evidence for all three: proptest laws (idempotence + shape for the Unicode slug, budget + prefix decomposition for byte truncation, escape-roundtrip + strict agreement + non-growth for lossy decoding), compat pins for the docs-core / audiobook / docs-pipeline migration semantics, and a kani verdict (or the recorded CBMC wall) in `crates/text-kit/REQUIREMENTS.md`.

## [0.1.1] - 2026-12-07

### Changed

- crates.io metadata and crate README (no API change).

## [0.1.0] - 2026-12-05

### Added

- `escape_html`: the five HTML entities (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`), single-pass scan.
- `unescape_html`: strict decoder for the kit entities plus decimal/hex numeric references; `None` on anything unknown or malformed.
- `escape_xml`: the five XML 1.0 predefined entities (apostrophe as `&apos;`, attribute-safe).
- `percent_encode`: RFC 3986 unreserved + caller-supplied safe set, uppercase hex, byte-wise.
- `percent_decode`: strict decode (bad `%` or invalid UTF-8 = `None`), the docs-compiler route-resolver behavior.
- `slugify`: ASCII fold, idempotent, matches `[a-z0-9]+(-[a-z0-9]+)*` or empty.
- `truncate_ellipsis` / `truncate_chars`: char-boundary-safe truncation; the ellipsis counts against the char budget.
- Evidence ladder: proptest laws (`tests/props.rs`), compat pins for the replaced hand-rolled originals (`tests/edges.rs`), kani totality harnesses (`src/verify.rs`, P1-P4 in `crates/text-kit/REQUIREMENTS.md`), iai benches.
- Absorbs the 16 hand-rolled duplicates from docs/algo-survey-2026-12-04.md (docs-compiler, docs-pipeline, polyfont, shroom-theme, audiobook). Consumer migrations are a follow-up task.
