//! Events LocDev can make up. They have the shape of the real ones, cut to
//! the fields most handlers read; every id is made up, so a handler that asks
//! the service for the object won't find it.

use locdev_core::webhooks::{WebhookProvider, WebhookSample};
use serde_json::{Value, json};

use crate::Headers;

fn stripe(event: &str, now: u64, object: Value) -> Value {
    json!({
        "id": "evt_locdev_sample",
        "object": "event",
        "created": now,
        "livemode": false,
        "pending_webhooks": 1,
        "type": event,
        "data": { "object": object },
    })
}

fn payment_intent(status: &str) -> Value {
    json!({
        "id": "pi_locdev_sample", "object": "payment_intent", "amount": 4990,
        "amount_received": if status == "succeeded" { 4990 } else { 0 },
        "currency": "usd", "customer": "cus_locdev_sample", "livemode": false,
        "metadata": {}, "status": status,
    })
}

/// Every sample, dated `now` (seconds).
pub fn all(now: u64) -> Vec<WebhookSample> {
    use WebhookProvider::*;
    let repository = json!({
        "id": 1, "name": "shop", "full_name": "octocat/shop", "private": false,
        "default_branch": "main", "html_url": "https://github.com/octocat/shop",
        "owner": { "login": "octocat", "id": 1 },
    });
    let sender = json!({ "login": "octocat", "id": 1, "type": "User" });
    let list: Vec<(WebhookProvider, &str, Value)> = vec![
        (
            Stripe,
            "checkout.session.completed",
            stripe(
                "checkout.session.completed",
                now,
                json!({
                    "id": "cs_test_locdev_sample", "object": "checkout.session",
                    "amount_total": 4990, "currency": "usd", "mode": "payment",
                    "client_reference_id": null, "customer": "cus_locdev_sample",
                    "customer_details": { "email": "ana@example.com", "name": "Ana" },
                    "metadata": {}, "payment_intent": "pi_locdev_sample",
                    "payment_status": "paid", "status": "complete", "subscription": null,
                }),
            ),
        ),
        (
            Stripe,
            "payment_intent.succeeded",
            stripe("payment_intent.succeeded", now, payment_intent("succeeded")),
        ),
        (
            Stripe,
            "payment_intent.payment_failed",
            stripe(
                "payment_intent.payment_failed",
                now,
                payment_intent("requires_payment_method"),
            ),
        ),
        (
            Stripe,
            "customer.subscription.deleted",
            stripe(
                "customer.subscription.deleted",
                now,
                json!({
                    "id": "sub_locdev_sample", "object": "subscription",
                    "customer": "cus_locdev_sample", "status": "canceled",
                    "canceled_at": now, "ended_at": now, "metadata": {},
                }),
            ),
        ),
        (
            Github,
            "ping",
            json!({ "zen": "Keep it logically awesome.", "hook_id": 1, "repository": repository, "sender": sender }),
        ),
        (
            Github,
            "push",
            json!({
                "ref": "refs/heads/main",
                "before": "0000000000000000000000000000000000000000",
                "after": "1111111111111111111111111111111111111111",
                "repository": repository, "sender": sender,
                "pusher": { "name": "octocat", "email": "octocat@example.com" },
                "commits": [{
                    "id": "1111111111111111111111111111111111111111",
                    "message": "A sample commit",
                    "author": { "name": "octocat", "email": "octocat@example.com" },
                    "added": [], "removed": [], "modified": ["README.md"],
                }],
            }),
        ),
        (
            Github,
            "pull_request.opened",
            json!({
                "action": "opened", "number": 1,
                "pull_request": {
                    "id": 1, "number": 1, "state": "open", "title": "A sample pull request",
                    "user": sender, "draft": false, "merged": false,
                    "head": { "ref": "feature", "sha": "1111111111111111111111111111111111111111" },
                    "base": { "ref": "main", "sha": "0000000000000000000000000000000000000000" },
                },
                "repository": repository, "sender": sender,
            }),
        ),
        (
            MercadoPago,
            "payment.created",
            json!({
                "id": 12345, "live_mode": false, "type": "payment",
                "date_created": "2026-01-01T10:00:00.000-03:00", "user_id": 44444,
                "api_version": "v1", "action": "payment.created",
                "data": { "id": "999999999" },
            }),
        ),
        (
            Shopify,
            "orders/create",
            json!({
                "id": 820982911946154508_u64, "name": "#1001", "email": "ana@example.com",
                "currency": "USD", "total_price": "49.90", "financial_status": "paid",
                "line_items": [{ "id": 1, "title": "T-shirt", "quantity": 1, "price": "49.90" }],
            }),
        ),
        (
            Paddle,
            "transaction.completed",
            json!({
                "event_id": "evt_locdev_sample", "event_type": "transaction.completed",
                "notification_id": "ntf_locdev_sample",
                "data": {
                    "id": "txn_locdev_sample", "status": "completed", "currency_code": "USD",
                    "customer_id": "ctm_locdev_sample", "custom_data": null,
                    "subscription_id": null, "items": [],
                },
            }),
        ),
        (
            Slack,
            "url_verification",
            json!({ "type": "url_verification", "token": "locdev", "challenge": "locdev-challenge" }),
        ),
        (
            Slack,
            "app_mention",
            json!({
                "type": "event_callback", "team_id": "T0LOCDEV", "api_app_id": "A0LOCDEV",
                "event_id": "Ev0LOCDEV", "event_time": now,
                "event": {
                    "type": "app_mention", "user": "U0LOCDEV", "channel": "C0LOCDEV",
                    "text": "<@U0BOT> hello", "ts": format!("{now}.000100"),
                },
            }),
        ),
        (
            Standard,
            "user.created",
            json!({
                "type": "user.created", "object": "event",
                "data": {
                    "id": "user_locdev_sample", "first_name": "Ana", "last_name": null,
                    "email_addresses": [{ "id": "idn_1", "email_address": "ana@example.com" }],
                },
            }),
        ),
        (Other, "test", json!({ "event": "test", "data": {} })),
    ];
    list.into_iter()
        .map(|(provider, event, body)| WebhookSample {
            provider,
            event: event.into(),
            body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        })
        .collect()
}

/// The headers `provider` sends with `event`, without the signature. `id`
/// is new for every webhook, as a real one's.
pub fn headers(provider: WebhookProvider, event: &str, id: &str, body: &[u8]) -> Headers {
    let json = serde_json::from_slice::<Value>(body).is_ok();
    let mut out: Headers = vec![(
        "content-type".into(),
        if json {
            "application/json"
        } else {
            "application/x-www-form-urlencoded"
        }
        .into(),
    )];
    let mut add = |name: &str, value: &str| out.push((name.into(), value.into()));
    add("user-agent", "LocDev-Webhooks");
    match provider {
        WebhookProvider::Github => {
            // `pull_request.opened`: the action is in the body.
            add("x-github-event", event.split('.').next().unwrap_or(event));
            add("x-github-delivery", id);
        }
        WebhookProvider::Shopify => {
            add("x-shopify-topic", event);
            add("x-shopify-webhook-id", id);
            add("x-shopify-shop-domain", "locdev-sample.myshopify.com");
        }
        WebhookProvider::MercadoPago => add("x-request-id", id),
        WebhookProvider::Standard => {
            // Svix's names: what Clerk's and Resend's libraries read.
            add("svix-id", &format!("msg_{id}"));
        }
        _ => {}
    }
    out
}

/// Mercado Pago puts the payment in the address too, and signs that.
pub fn path(provider: WebhookProvider, path: &str, body: &[u8]) -> String {
    if provider != WebhookProvider::MercadoPago || path.contains('?') {
        return path.to_string();
    }
    let json: Value = serde_json::from_slice(body).unwrap_or_default();
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    match (json["data"]["id"].as_str(), json["type"].as_str()) {
        (Some(id), Some(kind)) if plain(id) && kind.bytes().all(|b| b.is_ascii_graphic()) => {
            format!("{path}?data.id={id}&type={kind}")
        }
        _ => path.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event;

    #[test]
    fn a_sample_is_taken_for_the_real_thing() {
        for sample in all(1_800_000_000) {
            let body = sample.body.as_bytes();
            let mut headers = headers(sample.provider, &sample.event, "id1", body);
            let path = path(sample.provider, "/hook", body);
            let signed = crate::sign::sign(sample.provider, &path, &mut headers, body, "c2Vj", 1);
            assert_eq!(signed, sample.provider != WebhookProvider::Other);
            let provider = event::provider(&headers).unwrap_or(WebhookProvider::Other);
            assert_eq!(provider, sample.provider);
            let (name, _) = event::describe(provider, &headers, body);
            assert_eq!(name.as_deref(), Some(sample.event.as_str()));
        }
        let body = br#"{"type":"payment","data":{"id":"9"}}"#;
        assert_eq!(
            path(WebhookProvider::MercadoPago, "/mp", body),
            "/mp?data.id=9&type=payment"
        );
    }
}
