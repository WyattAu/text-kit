# Changelog

All notable changes to text-kit. Format: Keep a Changelog; versioning: semver.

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
