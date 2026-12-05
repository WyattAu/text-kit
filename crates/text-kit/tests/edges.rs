//! Unit tests pinning the semantics of the hand-rolled originals this
//! kit replaces (algo-survey-2026-12-04, text/web sweep: 16 impls across
//! docs-compiler, docs-pipeline, polyfont, shroom-theme, audiobook), so
//! the consumer migrations are provably behavior-compatible.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use text_kit::{
    escape_html, escape_xml, percent_decode, percent_encode, slugify, truncate_chars,
    truncate_ellipsis, unescape_html,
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
