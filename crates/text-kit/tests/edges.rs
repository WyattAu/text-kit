//! Unit tests pinning the semantics of the hand-rolled originals this
//! kit replaces (algo-survey-2026-12-04, text/web sweep: 16 impls across
//! docs-compiler, docs-pipeline, polyfont, shroom-theme, audiobook), so
//! the consumer migrations are provably behavior-compatible.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use text_kit::{
    escape_html, escape_xml, percent_decode, percent_encode, slugify, slugify_unicode,
    truncate_bytes, truncate_chars, truncate_ellipsis, unescape_html, unescape_html_lossy,
};

/// docs-pipeline `embeds.rs` `html_escape` (4 entities, `&` first) on
/// its own unit-test fixture from embeds.rs:306.
#[test]
fn ports_docs_pipeline_embeds_escape() {
    assert_eq!(escape_html("a&b\"c<d>e"), "a&amp;b&quot;c&lt;d&gt;e");
}

/// docs-pipeline `markdown.rs` `html_escape` (5 entities) and its
/// `decode_basic_entities` inverse on TOC-title text.
#[test]
fn ports_docs_pipeline_markdown_escape_and_decode() {
    let title = "Setup & <em>\"Config\"</em> it's";
    let escaped = escape_html(title);
    assert_eq!(
        escaped,
        "Setup &amp; &lt;em&gt;&quot;Config&quot;&lt;/em&gt; it&#39;s"
    );
    assert_eq!(unescape_html(&escaped), Some(title.to_string()));
    // decode_basic_entities' five named forms, kit-flavored.
    assert_eq!(
        unescape_html("&lt;&gt;&quot;&#39;&amp;"),
        Some("<>\"'&".to_string())
    );
}

/// docs-compiler `directives.rs` `html_escape` escapes exactly `&` `<`
/// `>`: the kit is character-identical on inputs without `"` or `'`
/// (and strictly safer on inputs with them; the seo.rs call site's
/// follow-up `replace('"', "&quot;")` becomes a no-op). The blank-line
/// guard that fn also carries is markdown-specific and stays there.
#[test]
fn ports_docs_compiler_escape_superset() {
    for plain in ["a & b < c > d", "&amp; <lt>", "no specials"] {
        let original = plain
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        assert_eq!(escape_html(plain), original);
    }
}

/// docs-compiler `serve.rs` `percent_decode` (route resolver): `None`
/// on malformed `%` sequences and non-UTF-8 results; `+` stays literal.
#[test]
fn ports_docs_compiler_route_percent_decode() {
    assert_eq!(
        percent_decode("%2Fetc%2Fpasswd"),
        Some("/etc/passwd".to_string())
    );
    assert_eq!(percent_decode("a%20b+c"), Some("a b+c".to_string()));
    assert_eq!(percent_decode("100%"), None);
    assert_eq!(percent_decode("%2"), None);
    assert_eq!(percent_decode("%G1"), None);
    assert_eq!(percent_decode("%C3"), None);
    assert_eq!(percent_decode("%C3%A9"), Some("é".to_string()));
}

/// Route-authoring round trip: the resolver pattern
/// `percent_decode(percent_encode(path, "/"))` recovers the path.
#[test]
fn route_encode_then_decode_roundtrip() {
    let path = "/docs/algo survey 2026/section two.html";
    let encoded = percent_encode(path, "/");
    assert_eq!(percent_decode(&encoded), Some(path.to_string()));
    assert_eq!(encoded, "/docs/algo%20survey%202026/section%20two.html");
}

/// polyfont / shroom-theme slug semantics: lowercase ASCII, non-alnum
/// to `-`, collapse runs, trim.
#[test]
fn ports_slug_semantics() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("--deep--dive--"), "deep-dive");
    assert_eq!(slugify("ABC def 123"), "abc-def-123");
    assert_eq!(slugify("!!!"), "");
}

/// docs-core `render.rs` heading-anchor slug (the migration it kept local
/// for URL stability): Unicode letters survive, non-alnum folds to `-`,
/// combining marks attach to the preceding kept char, runs collapse,
/// trim. The `"heading"` fallback for empty text is a call-site default
/// and stays there.
#[test]
fn ports_docs_core_unicode_slug() {
    assert_eq!(slugify_unicode("Getting started"), "getting-started");
    assert_eq!(slugify_unicode("Configure"), "configure");
    assert_eq!(slugify_unicode("Émigré"), "émigré");
    assert_eq!(slugify_unicode("Héllo, Wörld!"), "héllo-wörld");
    assert_eq!(slugify_unicode("--deep--dive--"), "deep-dive");
    assert_eq!(slugify_unicode(""), "");
    // The differential case: `İ` lowercases to `i` + combining dot above,
    // which docs-core keeps inside the word.
    assert_eq!(slugify_unicode("İstanbul"), "i\u{307}stanbul");
    // The ASCII flavor is untouched: non-ASCII still folds to `-`.
    assert_eq!(slugify("Héllo, Wörld!"), "h-llo-w-rld");
}

/// audiobook-core `sidecar.rs` / audiobook-conformance `truncate` cases,
/// ported to the byte-budget contract: ASCII that fits passes through,
/// multibyte text keeps whole chars, and the ellipsis counts against the
/// budget (the old wrapper appended it on top of a byte walk).
#[test]
fn ports_audiobook_byte_truncate() {
    assert_eq!(truncate_bytes("abc", 10, "…"), "abc");
    let s = "é".repeat(50);
    let t = truncate_bytes(&s, 5, "…");
    assert!(t.ends_with('…'));
    assert!(t.len() <= 5);
    assert_eq!(t, "é…"); // 2 + 3 bytes
                         // The old byte walk's failure class: a multibyte char straddling the
                         // budget must be dropped whole, never split.
    assert_eq!(truncate_bytes("🦞🦞", 5, "…"), "…");
    assert_eq!(truncate_bytes("aé→🦞b", 4, ""), "aé");
}

/// docs-pipeline `syntax.rs` `html_decode`: strict decode with the old
/// `unwrap_or_else` fallback. On real inputs (pulldown-cmark-escaped
/// code HTML) every reference is known, so lossy == strict; on junk the
/// old wrapper returned the WHOLE string unchanged, while the lossy
/// decoder keeps only the unknown reference literal and still decodes
/// the known entities around it.
#[test]
fn ports_docs_pipeline_lossy_decode() {
    let known = "&lt;code&gt; &amp; &quot;x&quot;";
    assert_eq!(unescape_html_lossy(known), "<code> & \"x\"");
    assert_eq!(
        unescape_html_lossy(known),
        unescape_html(known).unwrap_or_else(|| known.to_string())
    );
    // The old fallback vs the lossy policy, side by side.
    assert_eq!(unescape_html("&copy; &amp;"), None);
    assert_eq!(
        unescape_html("&copy; &amp;").unwrap_or_else(|| "&copy; &amp;".to_string()),
        "&copy; &amp;"
    );
    assert_eq!(unescape_html_lossy("&copy; &amp;"), "&copy; &");
    assert_eq!(unescape_html_lossy("&#xZZ;"), "&#xZZ;");
    assert_eq!(unescape_html_lossy("&amp"), "&amp");
}

/// The escape pair the kit publishes: HTML apostrophe flavor vs the XML
/// predefined entity, both decoded by one strict `unescape_html`.
#[test]
fn escape_flavors_and_their_shared_decoder() {
    assert_eq!(escape_html("it's"), "it&#39;s");
    assert_eq!(escape_xml("it's"), "it&apos;s");
    assert_eq!(unescape_html("it&#39;s"), Some("it's".to_string()));
    assert_eq!(unescape_html("it&apos;s"), Some("it's".to_string()));
}

/// The survey's live panic class: multibyte text truncated at a byte
/// offset. Every call here was a `byte index N is not a char boundary`
/// crash with naive slicing.
#[test]
fn truncate_is_boundary_safe_on_multibyte() {
    let s = "aé→🦞b";
    assert_eq!(truncate_chars(s, 4), "aé→🦞");
    assert_eq!(truncate_chars(s, 5), s);
    assert_eq!(truncate_ellipsis(s, 4, "..."), "a...");
    assert_eq!(truncate_ellipsis(s, 4, "…"), "aé→…");
    assert_eq!(truncate_chars("🦞🦞🦞", 2), "🦞🦞");
    assert_eq!(truncate_ellipsis("🦞🦞🦞", 3, "…"), "🦞🦞🦞"); // fits: no ellipsis
    assert_eq!(truncate_ellipsis("🦞🦞🦞", 2, "…"), "🦞…");
}
