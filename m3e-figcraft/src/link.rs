//! Reading a sketch out of a link, a hash or pasted JSON.
//!
//! The canvas keeps a design in the URL fragment, so nothing reaches a server: `#docz=` carries
//! the document as JSON, deflated (`deflate-raw`) and base64url-encoded without padding, and
//! `#doc=` carries the same JSON percent-encoded, for tools that cannot compress. A whole share
//! link, a bare fragment, or the JSON itself all read the same way.

use crate::model::Doc;

/// The largest document the importer accepts: a sketch is a few kilobytes, and the sandbox caps a
/// run's memory anyway.
const MAX_JSON: usize = 8 * 1024 * 1024;

/// Read a share link, a fragment, a base64url payload or plain JSON into a document.
pub fn read(text: &str) -> Result<Doc, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(String::from(
            "Paste a share link first: in m3e Canvas press Share, then Copy link.",
        ));
    }
    if trimmed.starts_with('{') {
        return parse(trimmed);
    }
    if let Some(payload) = value_after(trimmed, "docz=") {
        let bytes = base64url_decode(&payload).map_err(|e| format!("the link's `docz` part: {e}"))?;
        let json = inflate(&bytes)?;
        return parse(&json);
    }
    if let Some(payload) = value_after(trimmed, "doc=") {
        let json = percent_decode(&payload);
        return parse(&json);
    }
    // A bare payload (someone copied only the part after `#docz=`): deflate first, then plain base64.
    if let Ok(bytes) = base64url_decode(trimmed) {
        if let Ok(json) = inflate(&bytes) {
            if let Ok(doc) = parse(&json) {
                return Ok(doc);
            }
        }
        if let Ok(json) = String::from_utf8(bytes) {
            if json.trim_start().starts_with('{') {
                return parse(&json);
            }
        }
    }
    Err(String::from(
        "That doesn't look like an m3e Canvas link. Copy it from Share ▸ Copy link (`…#docz=…`).",
    ))
}

fn parse(json: &str) -> Result<Doc, String> {
    let doc: Doc = serde_json::from_str(json).map_err(|e| format!("the sketch's JSON: {e}"))?;
    if doc.frames.is_empty() && doc.groups.is_empty() {
        return Err(String::from("the link carries no screens and no parts"));
    }
    Ok(doc)
}

/// The text after `key` up to the next `&` or the end of the string.
fn value_after(text: &str, key: &str) -> Option<String> {
    let at = text.find(key)?;
    let rest = &text[at + key.len()..];
    let end = rest.find('&').unwrap_or(rest.len());
    let value = rest[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(String::from(value))
    }
}

fn inflate(bytes: &[u8]) -> Result<String, String> {
    let out = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, MAX_JSON)
        .map_err(|e| format!("the link's document is not readable deflate data ({e:?})"))?;
    String::from_utf8(out).map_err(|e| format!("the document is not UTF-8 text ({e})"))
}

/// base64url (RFC 4648 §5) without padding, as the canvas writes it.
pub fn base64url_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4 + 3);
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for ch in text.chars() {
        if ch.is_whitespace() || ch == '=' {
            continue;
        }
        let v = match ch {
            'A'..='Z' => ch as u32 - 'A' as u32,
            'a'..='z' => ch as u32 - 'a' as u32 + 26,
            '0'..='9' => ch as u32 - '0' as u32 + 52,
            '-' | '+' => 62,
            '_' | '/' => 63,
            _ => return Err(format!("`{ch}` is not a base64 character")),
        };
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_reads_without_padding() {
        // "hi" -> aGk
        assert_eq!(base64url_decode("aGk").unwrap(), b"hi".to_vec());
        assert_eq!(base64url_decode("-_8").unwrap(), vec![0xFB, 0xFF]);
    }

    #[test]
    fn a_plain_doc_hash_reads() {
        let json = r#"{"title":"Pantry","paletteKey":"purple","frames":[],"groups":[{"id":"g","x":0,"y":0,"axis":"x","items":[{"id":"a","kind":"button","label":"Go"}]}]}"#;
        let encoded: String = json
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() {
                    (b as char).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        let link = format!("https://lnkiai.github.io/m3e-canvas/#doc={encoded}");
        let doc = read(&link).expect("the hash should read");
        assert_eq!(doc.title, "Pantry");
        assert_eq!(doc.groups[0].items[0].kind, "button");
    }

    #[test]
    fn an_empty_link_says_what_to_do() {
        let err = read("   ").unwrap_err();
        assert!(err.contains("share link"));
    }
}
