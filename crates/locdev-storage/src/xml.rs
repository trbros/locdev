//! The little XML that S3 speaks.

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            c => out.push(c),
        }
    }
    out
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';') else { break };
        let entity = &rest[1..end];
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity.strip_prefix('#').and_then(|n| {
                let code = match n.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => n.parse().ok()?,
                };
                char::from_u32(code)
            }),
        };
        match c {
            Some(c) => out.push(c),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out + rest
}

/// The raw inside of each `<name>…</name>`. S3's documents never nest an
/// element in one of the same name.
pub fn blocks<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let close = format!("</{name}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find(&format!("<{name}")) {
        rest = &rest[at + name.len() + 1..];
        // `<Key>` isn't `<KeyCount>`; an attribute (xmlns) may follow.
        if !rest.starts_with(['>', ' ', '\n', '\r', '\t']) {
            continue;
        }
        let (Some(open), Some(end)) = (rest.find('>'), rest.find(&close)) else {
            break;
        };
        if open < end {
            out.push(&rest[open + 1..end]);
        }
        rest = &rest[end + close.len()..];
    }
    out
}

pub fn text(xml: &str, name: &str) -> Option<String> {
    blocks(xml, name).first().map(|t| unescape(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let key = "a&b <c>\"é.txt";
        let xml = format!(
            "<R xmlns=\"x\"><KeyCount>1</KeyCount><Contents><Key>{}</Key></Contents></R>",
            escape(key)
        );
        assert_eq!(text(&xml, "Key").as_deref(), Some(key));
        assert_eq!(text(&xml, "KeyCount").as_deref(), Some("1"));
        assert_eq!(
            text("<Key>&#x41;&#66;&nope;</Key>", "Key").unwrap(),
            "AB&nope;"
        );
        assert_eq!(text("<Key/>", "Key"), None);
    }
}
