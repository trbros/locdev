//! Each provider's signature, from its own documentation:
//!
//! - Stripe: <https://docs.stripe.com/webhooks#verify-manually>
//! - GitHub: <https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries>
//! - Mercado Pago: <https://www.mercadopago.com.br/developers/pt/docs/your-integrations/notifications/webhooks>
//! - Shopify: <https://shopify.dev/docs/apps/build/webhooks/verify-deliveries>
//! - Paddle: <https://developer.paddle.com/webhooks/signature-verification>
//! - Slack: <https://docs.slack.dev/authentication/verifying-requests-from-slack/>
//! - Standard Webhooks: <https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md>
//!
//! All of them are HMAC-SHA256; what changes is the signed text and where the
//! result goes.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use locdev_core::webhooks::{SignatureState, WebhookProvider};
use ring::hmac;

use crate::{Headers, header, query};

/// The names a signing secret usually has, most specific first.
pub fn usual_variables(provider: WebhookProvider) -> &'static [&'static str] {
    match provider {
        WebhookProvider::Stripe => &[
            "STRIPE_WEBHOOK_SECRET",
            "STRIPE_WEBHOOK_SIGNING_SECRET",
            "STRIPE_ENDPOINT_SECRET",
            "NUXT_STRIPE_WEBHOOK_SECRET",
        ],
        WebhookProvider::Github => &["GITHUB_WEBHOOK_SECRET", "GH_WEBHOOK_SECRET"],
        WebhookProvider::MercadoPago => &[
            "MERCADO_PAGO_WEBHOOK_SECRET",
            "MERCADOPAGO_WEBHOOK_SECRET",
            "MP_WEBHOOK_SECRET",
        ],
        WebhookProvider::Shopify => &[
            "SHOPIFY_WEBHOOK_SECRET",
            "SHOPIFY_API_SECRET",
            "SHOPIFY_CLIENT_SECRET",
        ],
        WebhookProvider::Paddle => &[
            "PADDLE_WEBHOOK_SECRET",
            "PADDLE_NOTIFICATION_WEBHOOK_SECRET",
        ],
        WebhookProvider::Slack => &["SLACK_SIGNING_SECRET"],
        WebhookProvider::Standard => &[
            "CLERK_WEBHOOK_SIGNING_SECRET",
            "CLERK_WEBHOOK_SECRET",
            "RESEND_WEBHOOK_SECRET",
            "SVIX_WEBHOOK_SECRET",
            "WEBHOOK_SECRET",
        ],
        WebhookProvider::Other => &[],
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u32>> = text.chars().map(|c| c.to_digit(16)).collect();
    let digits = digits.filter(|d| d.len() % 2 == 0)?;
    Some(digits.chunks(2).map(|p| (p[0] * 16 + p[1]) as u8).collect())
}

/// The key the provider makes out of the secret it shows.
fn key(provider: WebhookProvider, secret: &str) -> Option<hmac::Key> {
    let bytes = match provider {
        WebhookProvider::Standard => {
            let secret = secret.strip_prefix("whsec_").unwrap_or(secret);
            BASE64.decode(secret).ok()?
        }
        _ => secret.as_bytes().to_vec(),
    };
    Some(hmac::Key::new(hmac::HMAC_SHA256, &bytes))
}

/// What Mercado Pago signs: parts that aren't in the request are left out.
/// The id is the one in the address, not in the body.
fn mercado_pago(path: &str, request_id: Option<&str>, ts: &str) -> String {
    let id = query(path, "data.id").filter(|id| !id.is_empty());
    let id = id.map(|id| format!("id:{id};")).unwrap_or_default();
    let request = request_id
        .map(|r| format!("request-id:{};", r.trim()))
        .unwrap_or_default();
    format!("{id}{request}ts:{ts};")
}

/// The values of `name` in `t=1,v1=a,v1=b`.
fn fields<'a>(text: &'a str, separator: char, name: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(separator).filter_map(move |part| {
        let (key, value) = part.split_once('=')?;
        (key.trim() == name).then(|| value.trim())
    })
}

/// The Standard Webhooks headers, or Svix's names for the same three.
fn standard_prefix(headers: &[(String, String)]) -> &'static str {
    if header(headers, "svix-id").is_some() {
        "svix"
    } else {
        "webhook"
    }
}

fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// Whether the signature a webhook carries is the one `secret` makes. Its age
/// isn't judged: what LocDev keeps is old by nature.
pub fn check(
    provider: WebhookProvider,
    path: &str,
    headers: &[(String, String)],
    body: &[u8],
    secret: Option<&str>,
) -> SignatureState {
    let header = |name: &str| header(headers, name);
    // The text that was signed, and every signature that would do.
    let (message, signatures): (Vec<u8>, Vec<Option<Vec<u8>>>) = match provider {
        WebhookProvider::Other => return SignatureState::Unknown,
        WebhookProvider::Stripe => {
            let Some(value) = header("stripe-signature") else {
                return SignatureState::Unsigned;
            };
            let ts = fields(value, ',', "t").next().unwrap_or_default();
            (
                joined(&[ts.as_bytes(), b".", body]),
                fields(value, ',', "v1").map(unhex).collect(),
            )
        }
        WebhookProvider::Github => {
            let Some(value) = header("x-hub-signature-256") else {
                return SignatureState::Unsigned;
            };
            let value = value.strip_prefix("sha256=").unwrap_or_default();
            (body.to_vec(), vec![unhex(value)])
        }
        WebhookProvider::MercadoPago => {
            let Some(value) = header("x-signature") else {
                return SignatureState::Unsigned;
            };
            let ts = fields(value, ',', "ts").next().unwrap_or_default();
            (
                mercado_pago(path, header("x-request-id"), ts).into_bytes(),
                fields(value, ',', "v1").map(unhex).collect(),
            )
        }
        WebhookProvider::Shopify => {
            let Some(value) = header("x-shopify-hmac-sha256") else {
                return SignatureState::Unsigned;
            };
            (body.to_vec(), vec![BASE64.decode(value.trim()).ok()])
        }
        WebhookProvider::Paddle => {
            let Some(value) = header("paddle-signature") else {
                return SignatureState::Unsigned;
            };
            let ts = fields(value, ';', "ts").next().unwrap_or_default();
            (
                joined(&[ts.as_bytes(), b":", body]),
                fields(value, ';', "h1").map(unhex).collect(),
            )
        }
        WebhookProvider::Slack => {
            let Some(value) = header("x-slack-signature") else {
                return SignatureState::Unsigned;
            };
            let ts = header("x-slack-request-timestamp").unwrap_or_default();
            (
                joined(&[b"v0:", ts.as_bytes(), b":", body]),
                vec![unhex(value.strip_prefix("v0=").unwrap_or_default())],
            )
        }
        WebhookProvider::Standard => {
            let prefix = standard_prefix(headers);
            let Some(value) = header(&format!("{prefix}-signature")) else {
                return SignatureState::Unsigned;
            };
            let id = header(&format!("{prefix}-id")).unwrap_or_default();
            let ts = header(&format!("{prefix}-timestamp")).unwrap_or_default();
            let signatures: Vec<_> = value
                .split_whitespace()
                .filter_map(|s| s.strip_prefix("v1,"))
                .map(|s| BASE64.decode(s).ok())
                .collect();
            // `v1a`: a public key, which isn't in the site's environment.
            if signatures.is_empty() {
                return SignatureState::Unknown;
            }
            (
                joined(&[id.as_bytes(), b".", ts.as_bytes(), b".", body]),
                signatures,
            )
        }
    };
    let Some(secret) = secret else {
        return SignatureState::NoSecret;
    };
    let Some(key) = key(provider, secret) else {
        return SignatureState::Invalid;
    };
    let valid = signatures
        .iter()
        .flatten()
        .any(|signature| hmac::verify(&key, &message, signature).is_ok());
    if valid {
        SignatureState::Valid
    } else {
        SignatureState::Invalid
    }
}

fn set(headers: &mut Headers, name: &str, value: String) {
    headers.retain(|(k, _)| k != name);
    headers.push((name.to_string(), value));
}

/// Signs again, as the provider would at `now` (seconds): most libraries
/// refuse a signature older than a few minutes. `false` when there is
/// nothing LocDev can sign with this secret.
pub fn sign(
    provider: WebhookProvider,
    path: &str,
    headers: &mut Headers,
    body: &[u8],
    secret: &str,
    now: u64,
) -> bool {
    let Some(key) = key(provider, secret) else {
        return false;
    };
    let ts = now.to_string();
    let mac = |parts: &[&[u8]]| hmac::sign(&key, &joined(parts)).as_ref().to_vec();
    match provider {
        WebhookProvider::Other => return false,
        WebhookProvider::Stripe => {
            let v1 = hex(&mac(&[ts.as_bytes(), b".", body]));
            set(headers, "stripe-signature", format!("t={ts},v1={v1}"));
        }
        WebhookProvider::Github => {
            // The SHA-1 one is only there for old receivers; LocDev would
            // leave it wrong, so it goes.
            headers.retain(|(k, _)| k != "x-hub-signature");
            set(
                headers,
                "x-hub-signature-256",
                format!("sha256={}", hex(&mac(&[body]))),
            );
        }
        WebhookProvider::MercadoPago => {
            let manifest = mercado_pago(path, header(headers, "x-request-id"), &ts);
            let v1 = hex(&mac(&[manifest.as_bytes()]));
            set(headers, "x-signature", format!("ts={ts},v1={v1}"));
        }
        WebhookProvider::Shopify => {
            set(
                headers,
                "x-shopify-hmac-sha256",
                BASE64.encode(mac(&[body])),
            );
        }
        WebhookProvider::Paddle => {
            let h1 = hex(&mac(&[ts.as_bytes(), b":", body]));
            set(headers, "paddle-signature", format!("ts={ts};h1={h1}"));
        }
        WebhookProvider::Slack => {
            let v0 = hex(&mac(&[b"v0:", ts.as_bytes(), b":", body]));
            set(headers, "x-slack-request-timestamp", ts);
            set(headers, "x-slack-signature", format!("v0={v0}"));
        }
        WebhookProvider::Standard => {
            let prefix = standard_prefix(headers);
            let id = header(headers, &format!("{prefix}-id"))
                .unwrap_or_default()
                .to_string();
            let v1 = BASE64.encode(mac(&[id.as_bytes(), b".", ts.as_bytes(), b".", body]));
            set(headers, &format!("{prefix}-timestamp"), ts);
            set(headers, &format!("{prefix}-signature"), format!("v1,{v1}"));
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(list: &[(&str, &str)]) -> Headers {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// The example in GitHub's documentation.
    #[test]
    fn githubs_own_example() {
        let mut signed = Headers::new();
        let secret = "It's a Secret to Everybody";
        let body = b"Hello, World!";
        assert!(sign(
            WebhookProvider::Github,
            "/",
            &mut signed,
            body,
            secret,
            0
        ));
        assert_eq!(
            header(&signed, "x-hub-signature-256"),
            Some("sha256=757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17")
        );
    }

    /// The example in Svix's documentation.
    #[test]
    fn svixs_own_example() {
        let signed = headers(&[
            ("svix-id", "msg_loFOjxBNrRLzqYUf"),
            ("svix-timestamp", "1731705121"),
            (
                "svix-signature",
                "v1,rAvfW3dJ/X/qxhsaXPOyyCGmRKsaKWcsNccKXlIktD0=",
            ),
        ]);
        let body = br#"{"event_type":"ping","data":{"success":true}}"#;
        let check = |secret| check(WebhookProvider::Standard, "/", &signed, body, secret);
        assert_eq!(
            check(Some("whsec_plJ3nmyCDGBKInavdOK15jsl")),
            SignatureState::Valid
        );
        assert_eq!(
            check(Some("whsec_AAAAnmyCDGBKInavdOK15jsl")),
            SignatureState::Invalid
        );
        assert_eq!(check(None), SignatureState::NoSecret);
    }

    /// Slack's documentation: a slash command, signed with its example secret.
    #[test]
    fn slacks_own_example() {
        let body = b"token=xyzz0WbapA4vBCDEFasx0q6G&team_id=T1DC2JH3J&team_domain=testteamnow&channel_id=G8PSS9T3V&channel_name=foobar&user_id=U2CERLKJA&user_name=roadrunner&command=%2Fwebhook-collect&text=&response_url=https%3A%2F%2Fhooks.slack.com%2Fcommands%2FT1DC2JH3J%2F397700885554%2F96rGlfmibIGlgcZRskXaIFfN&trigger_id=398738663015.47445629121.803a0bc887a14d10d2c447fce8b6703c";
        let mut signed = Headers::new();
        let secret = "8f742231b10e8888abcd99yyyzzz85a5";
        sign(
            WebhookProvider::Slack,
            "/",
            &mut signed,
            body,
            secret,
            1531420618,
        );
        assert_eq!(
            header(&signed, "x-slack-signature"),
            Some("v0=a2114d57b48eac39b9ad189dd8316235a7b4a8d21a10bd27519666489c69b503")
        );
    }

    #[test]
    fn what_locdev_signs_it_accepts_and_a_changed_body_not() {
        for provider in WebhookProvider::ALL {
            if provider == WebhookProvider::Other {
                continue;
            }
            let path = "/hook?data.id=99&type=payment";
            let mut signed = headers(&[("webhook-id", "msg_1"), ("x-request-id", "req-1")]);
            assert_eq!(
                check(provider, path, &signed, b"{}", Some("c2VjcmV0")),
                SignatureState::Unsigned
            );
            assert!(sign(
                provider,
                path,
                &mut signed,
                b"{}",
                "c2VjcmV0",
                1_800_000_000
            ));
            let check = |path, body, secret| check(provider, path, &signed, body, Some(secret));
            assert_eq!(check(path, b"{}", "c2VjcmV0"), SignatureState::Valid);
            assert_eq!(check(path, b"{}", "b3RoZXI="), SignatureState::Invalid);
            if provider == WebhookProvider::MercadoPago {
                // It signs the payment's id in the address, not the body.
                assert_eq!(
                    check("/hook?data.id=98", b"{}", "c2VjcmV0"),
                    SignatureState::Invalid
                );
            } else {
                assert_eq!(check(path, b"{ }", "c2VjcmV0"), SignatureState::Invalid);
            }
        }
    }

    #[test]
    fn mercado_pago_leaves_out_what_is_missing() {
        assert_eq!(
            mercado_pago("/h?data.id=9&type=payment", Some("abc"), "1"),
            "id:9;request-id:abc;ts:1;"
        );
        assert_eq!(mercado_pago("/h", None, "1"), "ts:1;");
    }
}
