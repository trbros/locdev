//! Who sent a webhook and what it is about.

use locdev_core::webhooks::WebhookProvider;
use serde_json::Value;

use crate::header;

/// The provider, by a header only its webhooks have. `None`: an ordinary
/// request as far as LocDev can tell.
pub fn provider(headers: &[(String, String)]) -> Option<WebhookProvider> {
    let has = |name| header(headers, name).is_some();
    Some(if has("stripe-signature") {
        WebhookProvider::Stripe
    } else if has("x-github-event") {
        WebhookProvider::Github
    } else if has("x-shopify-topic") {
        WebhookProvider::Shopify
    } else if has("paddle-signature") {
        WebhookProvider::Paddle
    } else if has("x-slack-signature") {
        WebhookProvider::Slack
    } else if header(headers, "x-signature").is_some_and(|v| v.trim_start().starts_with("ts=")) {
        WebhookProvider::MercadoPago
    } else if (has("webhook-id") && has("webhook-signature"))
        || (has("svix-id") && has("svix-signature"))
    {
        WebhookProvider::Standard
    } else {
        return None;
    })
}

fn text(value: &Value, path: &[&str]) -> Option<String> {
    let found = path.iter().try_fold(value, |v, key| v.get(key))?;
    match found {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// The event's name and the service's id for it.
pub fn describe(
    provider: WebhookProvider,
    headers: &[(String, String)],
    body: &[u8],
) -> (Option<String>, Option<String>) {
    let json: Value = serde_json::from_slice(body).unwrap_or_default();
    let body = |names: &[&str]| names.iter().find_map(|name| text(&json, &[name]));
    let header = |name| header(headers, name).map(str::to_string);
    let (event, id) = match provider {
        WebhookProvider::Github => (
            header("x-github-event").map(|event| match body(&["action"]) {
                Some(action) => format!("{event}.{action}"),
                None => event,
            }),
            header("x-github-delivery"),
        ),
        WebhookProvider::Shopify => (header("x-shopify-topic"), header("x-shopify-webhook-id")),
        WebhookProvider::Paddle => (body(&["event_type"]), body(&["event_id"])),
        WebhookProvider::MercadoPago => (body(&["action", "type"]), body(&["id"])),
        WebhookProvider::Slack => (
            text(&json, &["event", "type"]).or_else(|| body(&["type"])),
            body(&["event_id"]),
        ),
        WebhookProvider::Standard => (
            body(&["type", "event_type", "event"]),
            header("webhook-id").or_else(|| header("svix-id")),
        ),
        WebhookProvider::Stripe | WebhookProvider::Other => (
            body(&["type", "event_type", "event", "action"]),
            body(&["id"]),
        ),
    };
    // It ends up in a list: one short line.
    let short = |s: String| -> String { s.chars().filter(|c| !c.is_control()).take(120).collect() };
    (event.map(short), id.map(short))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn providers_are_told_by_their_headers() {
        let of = |list| provider(&headers(list));
        assert_eq!(
            of(&[("stripe-signature", "t=1")]),
            Some(WebhookProvider::Stripe)
        );
        assert_eq!(
            of(&[("svix-id", "a"), ("svix-signature", "v1,b")]),
            Some(WebhookProvider::Standard)
        );
        assert_eq!(
            of(&[("x-signature", "ts=1,v1=a")]),
            Some(WebhookProvider::MercadoPago)
        );
        // Other services use the same header their own way.
        assert_eq!(of(&[("x-signature", "abc")]), None);
        assert_eq!(of(&[("content-type", "application/json")]), None);
    }

    #[test]
    fn events_have_their_names() {
        let github = headers(&[
            ("x-github-event", "pull_request"),
            ("x-github-delivery", "d1"),
        ]);
        assert_eq!(
            describe(WebhookProvider::Github, &github, br#"{"action":"opened"}"#),
            (Some("pull_request.opened".into()), Some("d1".into()))
        );
        assert_eq!(
            describe(
                WebhookProvider::MercadoPago,
                &[],
                br#"{"id":12,"type":"payment","action":"payment.created"}"#
            ),
            (Some("payment.created".into()), Some("12".into()))
        );
        assert_eq!(
            describe(WebhookProvider::Other, &[], b"a=1&b=2"),
            (None, None)
        );
    }
}
