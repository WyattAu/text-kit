//! Strict entity decoding: the exact inverse of [`escape_html`] /
//! [`escape_xml`](crate::escape_xml) on every input.

use alloc::string::String;

/// Decode the named entities the kit escapes (`amp`, `lt`, `gt`,
/// `quot`, `apos`) plus numeric character references in decimal
/// (`&#39;`) and hex (`&#x27;`, case-insensitive `x` and digits).
///
/// Strictness policy: **`None` on anything unrecognized, all-or-nothing.**
/// An unknown named entity (`&copy;`), a malformed or unterminated
/// reference (`&amp` with no semicolon, `&#;`, `&#x;`, a bare `&`, a `&`
/// followed by whitespace), and a numeric reference that is not a Unicode
/// scalar value (surrogate half, above U+10FFFF) all make the whole call
/// return `None`. There is no partial output and no passthrough. Callers
/// that want the docs stack's old lossy behavior can wrap with
/// `unwrap_or_else(|| input.to_string())`.
///
/// Because [`escape_html`](crate::escape_html) emits `&` only at entity
/// heads, `unescape_html(escape_html(x))` is `Some(x)` for every `x`.
///
/// ```
/// use text_kit::unescape_html;
///
/// assert_eq!(unescape_html("a &amp; b"), Some("a & b".to_string()));
/// assert_eq!(unescape_html("&#39;quoted&#x22;"), Some("'quoted\"".to_string()));
/// assert_eq!(unescape_html("&apos;"), Some("'".to_string()));
/// assert_eq!(unescape_html("&copy; 2026"), None);
/// assert_eq!(unescape_html("bare & amp"), None);
/// assert_eq!(unescape_html("&#xD800;"), None);
/// ```
#[must_use]
pub fn unescape_html(input: &str) -> Option<String> {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
            continue;
        }
        // '&' opens a reference: scan to the terminating ';'. Entity
        // names and numeric bodies never contain '&' or whitespace, so
        // either ends the scan with the reference unterminated (None).
        let mut body = String::new();
        let mut terminated = false;
        for nc in chars.by_ref() {
            if nc == ';' {
                terminated = true;
                break;
            }
            if nc == '&' || nc.is_whitespace() {
                break;
            }
            body.push(nc);
        }
        if !terminated {
            return None;
        }
        out.push(decode_reference(&body)?);
    }
    Some(out)
}

/// Lossy entity decoding: like [`unescape_html`], but an unrecognized
/// reference is kept as literal text instead of failing the whole call.
///
/// The exact policy: a reference is `&` followed by a body. The body scan
/// stops at `;` (the terminator, consumed), or at `&`, whitespace, or end
/// of input (not consumed - they stay ordinary text). If the body decodes
/// (one of the five named entities, or a decimal/hex numeric reference to
/// a Unicode scalar) it is replaced by the decoded char. Otherwise the
/// literal text is preserved verbatim: `&body;` when terminated, `&body`
/// when not. Unknown named entities (`&copy;`), malformed numeric
/// references (`&#;`, `&#xZZ;`), non-scalar values (`&#xD800;`) and
/// unterminated references (`&amp`) all fall into that last case.
///
/// This is the wrapper every lossy decode site wrote by hand as
/// `unescape_html(s).unwrap_or_else(|| s.to_string())`, except that one
/// bad reference no longer discards the good decodes around it.
///
/// ```
/// use text_kit::unescape_html_lossy;
///
/// assert_eq!(unescape_html_lossy("a &amp; b"), "a & b");
/// assert_eq!(unescape_html_lossy("&copy; 2026"), "&copy; 2026");
/// assert_eq!(unescape_html_lossy("a &amp; &copy; b"), "a & &copy; b");
/// assert_eq!(unescape_html_lossy("&#xD800;"), "&#xD800;");
/// assert_eq!(unescape_html_lossy("bare & amp"), "bare & amp");
/// ```
#[must_use]
pub fn unescape_html_lossy(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '&' {
            out.push(c);
            continue;
        }
        // Collect the reference body without consuming the char that
        // ends the scan (`&`, whitespace, or `;`).
        let mut body = String::new();
        let mut terminated = false;
        while let Some(&nc) = chars.peek() {
            if nc == ';' {
                chars.next();
                terminated = true;
                break;
            }
            if nc == '&' || nc.is_whitespace() {
                break;
            }
            body.push(nc);
            chars.next();
        }
        match decode_reference(&body) {
            Some(decoded) if terminated => out.push(decoded),
            _ => {
                out.push('&');
                out.push_str(&body);
                if terminated {
                    out.push(';');
                }
            }
        }
    }
    out
}

/// One `&...;` body to its char, or `None` if unknown/malformed.
fn decode_reference(body: &str) -> Option<char> {
    if let Some(rest) = body.strip_prefix('#') {
        let (radix, digits) = match rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
            Some(hex) => (16, hex),
            None => (10, rest),
        };
        let value = u32::from_str_radix(digits, radix).ok()?;
        char::from_u32(value)
    } else {
        match body {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{unescape_html, unescape_html_lossy};
    use alloc::string::{String, ToString};

    #[test]
    fn inverts_the_kit_escapes() {
        assert_eq!(
            unescape_html("&amp;&lt;&gt;&quot;&#39;&apos;"),
            Some("&<>\"''".to_string())
        );
    }

    #[test]
    fn numeric_forms() {
        assert_eq!(unescape_html("&#65;"), Some("A".to_string()));
        assert_eq!(unescape_html("&#x41;"), Some("A".to_string()));
        assert_eq!(unescape_html("&#X41;"), Some("A".to_string()));
        assert_eq!(unescape_html("&#x1F99E;"), Some("🦞".to_string()));
    }

    #[test]
    fn strict_on_unknown_and_malformed() {
        assert_eq!(unescape_html("&copy;"), None);
        assert_eq!(unescape_html("&AMP;"), None);
        assert_eq!(unescape_html("trailing &"), None);
        assert_eq!(unescape_html("&amp"), None);
        assert_eq!(unescape_html("&#;"), None);
        assert_eq!(unescape_html("&#x;"), None);
        assert_eq!(unescape_html("&#xZZ;"), None);
        assert_eq!(unescape_html("&#1114112;"), None); // above U+10FFFF
        assert_eq!(unescape_html("&#xD800;"), None); // surrogate half
        assert_eq!(unescape_html(""), Some(String::new()));
    }

    #[test]
    fn lossy_decodes_what_it_knows_and_keeps_the_rest() {
        assert_eq!(unescape_html_lossy("a &amp; b"), "a & b".to_string());
        assert_eq!(
            unescape_html_lossy("&lt;&gt;&quot;&#39;&apos;"),
            "<>\"''".to_string()
        );
        assert_eq!(unescape_html_lossy("&#65;&#x42;"), "AB".to_string());
        // Unknown named entity: literal, but neighbors still decode.
        assert_eq!(
            unescape_html_lossy("a &amp; &copy; b"),
            "a & &copy; b".to_string()
        );
        // Malformed / non-scalar numeric references: literal.
        assert_eq!(unescape_html_lossy("&#xZZ;"), "&#xZZ;".to_string());
        assert_eq!(unescape_html_lossy("&#xD800;"), "&#xD800;".to_string());
        assert_eq!(unescape_html_lossy("&#;"), "&#;".to_string());
        // Unterminated and bare-ampersand forms: literal.
        assert_eq!(unescape_html_lossy("&amp"), "&amp".to_string());
        assert_eq!(unescape_html_lossy("bare & amp"), "bare & amp".to_string());
        assert_eq!(unescape_html_lossy("trailing &"), "trailing &".to_string());
        assert_eq!(unescape_html_lossy("&&amp;"), "&&".to_string());
        assert_eq!(unescape_html_lossy(""), String::new());
    }
}
