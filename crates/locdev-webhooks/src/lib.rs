//! Webhooks: telling who sent one, checking and making its signature, sample
//! events, and the ones each site received. No network here.

pub mod event;
pub mod samples;
pub mod sign;
pub mod store;

/// Header names in lower case, as HTTP/2 and hyper have them.
pub type Headers = Vec<(String, String)>;

pub fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// The value of `name` in a path's query (`/hook?data.id=1`), decoded.
pub(crate) fn query(path: &str, name: &str) -> Option<String> {
    let (_, query) = path.split_once('?')?;
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (decode(key) == name).then(|| decode(value))
    })
}

fn decode(text: &str) -> String {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        let hex = |b: Option<u8>| (b? as char).to_digit(16);
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let mut ahead = bytes.clone();
                match (hex(ahead.next()), hex(ahead.next())) {
                    (Some(high), Some(low)) => {
                        bytes = ahead;
                        (high * 16 + low) as u8
                    }
                    _ => b'%',
                }
            }
            b => b,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}
