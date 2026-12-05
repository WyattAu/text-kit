//! Entity escaping for HTML text/attribute content and XML content.
//!
//! Single-pass char scan: the output never contains a raw `<`, `>`, `"`,
//! or `'`, and contains `&` only as the head of one of the five entity
//! sequences. This invariant is what makes [`crate::unescape_html`] an
//! exact inverse on every input.

use alloc::string::String;

/// Escape a string for inclusion in HTML text content or a
/// double-quoted HTML attribute.
///
/// The five HTML-sensitive characters map to their canonical entities:
/// `&` to `&amp;`, `<` to `&lt;`, `>` to `&gt;`, `"` to `&quot;`, and
/// `'` to `&#39;` (the numeric form the HTML ecosystem uses everywhere;
/// the XML predefined form is [`escape_xml`]). Every other character,
/// multibyte sequences included, passes through unchanged.
///
/// This is a strict superset of the three-entity text-only escape it
/// replaces in docs-compiler: extra escaping is safe in every HTML
/// context, and that call site's follow-up `replace('"', "&quot;")`
/// becomes a no-op.
///
/// ```
/// use text_kit::escape_html;
///
/// assert_eq!(escape_html("a & b"), "a &amp; b");
/// assert_eq!(escape_html("<script>\"x\"</script>"), "&lt;script&gt;&quot;x&quot;&lt;/script&gt;");
/// assert_eq!(escape_html("it's"), "it&#39;s");
/// assert_eq!(escape_html("héllo→"), "héllo→");
/// ```
#[must_use]
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Escape a string for inclusion in XML element content or an XML
/// attribute value.
///
/// The five XML 1.0 predefined entities: `&amp;`, `&lt;`, `&gt;`,
/// `&quot;`, and `&apos;` (the apostrophe flavor that makes the output
/// attribute-safe in both single- and double-quoted attributes).
///
/// ```
/// use text_kit::escape_xml;
///
/// assert_eq!(escape_xml("it's a \"test\" & <x>"), "it&apos;s a &quot;test&quot; &amp; &lt;x&gt;");
/// ```
#[must_use]
pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{escape_html, escape_xml};
    use alloc::string::{String, ToString};

    #[test]
    fn html_escapes_all_five() {
        assert_eq!(
            escape_html("&<>\"'"),
            "&amp;&lt;&gt;&quot;&#39;".to_string()
        );
    }

    #[test]
    fn xml_apostrophe_flavor() {
        assert_eq!(escape_xml("'"), "&apos;".to_string());
        assert_eq!(escape_html("'"), "&#39;".to_string());
    }

    #[test]
    fn passthrough_is_verbatim() {
        assert_eq!(escape_html("héllo→ 🦞 \n\t"), "héllo→ 🦞 \n\t".to_string());
        assert_eq!(escape_xml(""), String::new());
    }
}
