// Webhooks for the mock backend: one site with a payment that failed once.
// The real capture, signatures and samples are in `locdev-webhooks`.

import { DaemonError } from "./errors";
import type {
  WebhookDelivery,
  WebhookDetail,
  WebhookRequest,
  WebhookResponse,
  WebhookSample,
  WebhookSettings,
} from "./protocol";

const samples: WebhookSample[] = [
  {
    provider: "stripe",
    event: "checkout.session.completed",
    body: JSON.stringify({ id: "evt_locdev_sample", type: "checkout.session.completed" }, null, 2),
  },
  {
    provider: "github",
    event: "push",
    body: JSON.stringify({ ref: "refs/heads/main", commits: [] }, null, 2),
  },
  {
    provider: "mercado_pago",
    event: "payment.created",
    body: JSON.stringify({ type: "payment", action: "payment.created", data: { id: "999999999" } }, null, 2),
  },
];

const now = Date.now();
const delivery = (at: number, status: number | null, body: string, extra: Partial<WebhookDelivery> = {}) => ({
  at,
  replay: false,
  signed: false,
  status,
  ms: 38,
  error: null,
  headers: [["content-type", "application/json"]] as [string, string][],
  body,
  truncated: false,
  ...extra,
});

function make(
  id: string,
  at: number,
  sample: WebhookSample,
  path: string,
  source: WebhookDetail["summary"]["source"],
  d: WebhookDelivery,
): WebhookDetail {
  return {
    summary: {
      id,
      site: "acme-shop",
      at,
      provider: sample.provider,
      event: sample.event,
      method: "POST",
      path,
      size: sample.body.length,
      source,
      deliveries: 1,
      status: d.status,
      error: d.error,
    },
    event_id: "evt_1",
    of: null,
    headers: [
      ["content-type", "application/json"],
      ["stripe-signature", "t=1798397357,v1=5257a869e7ec"],
      ["user-agent", "Stripe/1.0 (+https://stripe.com/docs/webhooks)"],
    ],
    body: sample.body,
    signature:
      sample.provider === "stripe"
        ? { state: "valid", variable: "STRIPE_WEBHOOK_SECRET" }
        : { state: "no_secret", variable: null },
    deliveries: [d],
  };
}

const kept = new Map<string, WebhookDetail[]>([
  [
    "acme-shop",
    [
      make(
        "2",
        now - 60_000,
        samples[0],
        "/api/webhook",
        "tunnel",
        delivery(now - 60_000, 500, '{"error":"order not found"}'),
      ),
      make(
        "1",
        now - 3_600_000,
        samples[1],
        "/hooks/github",
        "tunnel",
        delivery(now - 3_600_000, null, "", { error: "the site isn't running" }),
      ),
    ],
  ],
]);
const settings = new Map<string, WebhookSettings>();

export function handleWebhooks(req: WebhookRequest, sites: { name: string; url: string }[]): WebhookResponse {
  const listOf = (site: string) => kept.get(site) ?? [];
  const find = (site: string, id: string) => {
    const found = listOf(site).find((w) => w.summary.id === id);
    if (!found) throw new DaemonError("app", `there is no webhook ${id}`, "NOT_FOUND");
    return found;
  };
  const status = (): WebhookResponse => ({
    type: "webhook_status",
    samples,
    sites: sites.map((s) => ({
      ...s,
      running: true,
      settings: settings.get(s.name) ?? {},
      secrets: s.name === "acme-shop" ? [{ provider: "stripe", variable: "STRIPE_WEBHOOK_SECRET", found: true }] : [],
      count: listOf(s.name).length,
      paths: s.name === "acme-shop" ? { stripe: "/api/webhook", github: "/hooks/github" } : {},
      public_url: s.name === "acme-shop" ? "https://calm-fox-river.trycloudflare.com" : null,
      public_blocked: false,
    })),
  });
  const add = (site: string, w: WebhookDetail): WebhookResponse => {
    w.summary.site = site;
    kept.set(site, [w, ...listOf(site)]);
    return { type: "webhook", ...structuredClone(w) };
  };
  switch (req.type) {
    case "webhook_status":
      return status();
    case "webhook_list":
      return { type: "webhooks", webhooks: listOf(req.site).map((w) => structuredClone(w.summary)) };
    case "webhook_get":
      return { type: "webhook", ...structuredClone(find(req.site, req.id)) };
    case "webhook_replay": {
      const w = find(req.site, req.id);
      const at = Date.now();
      const d = delivery(at, 200, '{"received":true}', { signed: !req.original });
      const path = req.path ?? w.summary.path;
      const body = req.body ?? w.body;
      if (path !== w.summary.path || body !== w.body) {
        const { provider, event } = w.summary;
        const sample = { provider, event: event ?? "", body: body ?? "" };
        return add(req.site, { ...make(String(at), at, sample, path, "edited", d), of: w.summary.id });
      }
      w.deliveries.unshift({ ...d, replay: true });
      w.summary.deliveries += 1;
      w.summary.status = 200;
      w.summary.error = null;
      return { type: "webhook", ...structuredClone(w) };
    }
    case "webhook_send": {
      const at = Date.now();
      const { provider, event, body } = req;
      return add(
        req.site,
        make(String(at), at, { provider, event, body }, req.path, "sample", delivery(at, 200, "ok", { signed: true })),
      );
    }
    case "webhook_settings":
      settings.set(req.site, req.settings);
      return status();
    case "webhook_clear":
      kept.set(req.site, req.id ? listOf(req.site).filter((w) => w.summary.id !== req.id) : []);
      return { type: "webhooks", webhooks: listOf(req.site).map((w) => w.summary) };
  }
}
