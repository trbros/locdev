import {
  Copy,
  Globe,
  Pencil,
  RotateCw,
  Send,
  Settings2,
  ShieldAlert,
  ShieldCheck,
  ShieldQuestion,
  Trash2,
} from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { useCrumbs, ViewHeading } from "@/components/page";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { EditDialog, PROVIDERS, SampleDialog, SettingsDialog } from "@/components/webhook-dialogs";
import { errorMessage } from "@/hooks/use-daemon";
import { useWebhook, useWebhookActions, useWebhookList, useWebhooks } from "@/hooks/use-webhooks";
import { webhookError } from "@/lib/daemon-text";
import { intlLocale, t } from "@/lib/i18n";
import { subById, viewById } from "@/lib/nav";
import type { SignatureCheck, WebhookDelivery, WebhookSample, WebhookSite, WebhookSummary } from "@/lib/protocol";
import { copyText } from "@/lib/system";
import { useUi } from "@/lib/ui-state";
import { cn } from "@/lib/utils";

const when = (ms: number) => new Date(ms).toLocaleString(intlLocale, { dateStyle: "short", timeStyle: "medium" });

function copy(text: string) {
  void copyText(text).then(() => toast.success(t("Copied")));
}

function pretty(text: string) {
  try {
    return JSON.stringify(JSON.parse(text), null, 2);
  } catch {
    return text;
  }
}

function Status({ status, error }: Pick<WebhookDelivery, "status" | "error">) {
  return (
    <span
      className={cn(
        "w-12 shrink-0 font-mono text-[12px]",
        status && status < 400 ? "text-phosphor" : status || error ? "text-destructive" : "text-muted-foreground",
      )}
    >
      {status ?? (error ? t("failed") : "…")}
    </span>
  );
}

export function WebhooksView() {
  const view = viewById("tools");
  const crumbs = useCrumbs(view, subById(view, "webhooks")!);
  const webhooks = useWebhooks();
  const [chosen, setChosen] = useState<string | null>(null);
  const sites = webhooks.data?.sites ?? [];
  const site = sites.find((s) => s.name === chosen) ?? sites.find((s) => s.count > 0) ?? sites[0];
  return (
    <div className="flex h-full flex-col">
      <div className="px-8 pt-5 pb-3">
        <ViewHeading
          view={view}
          title={t("Webhooks")}
          crumbs={crumbs}
          description={t(
            "What Stripe, GitHub, Mercado Pago and others sent to your sites. Kept even when the site was off.",
          )}
        />
      </div>
      {webhooks.isPending ? (
        <Skeleton className="m-8 h-40" />
      ) : webhooks.isError ? (
        <p className="p-8 text-sm text-destructive">{errorMessage(webhooks.error)}</p>
      ) : !site ? (
        <p className="p-8 text-sm text-muted-foreground">{t("Add a site first: webhooks arrive at one.")}</p>
      ) : (
        <div className="flex min-h-0 flex-1 border-t">
          <nav aria-label={t("Sites")} className="flex w-44 shrink-0 flex-col gap-0.5 overflow-y-auto border-r p-2">
            {sites.map((s) => (
              <button
                type="button"
                key={s.name}
                aria-current={s.name === site.name}
                onClick={() => setChosen(s.name)}
                className={cn(
                  "flex items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[13px] text-muted-foreground hover:bg-foreground/5 hover:text-foreground",
                  s.name === site.name && "bg-foreground/[0.07] text-foreground",
                )}
              >
                <Globe className="size-3.5 shrink-0" />
                <span className="truncate">{s.name}</span>
                {s.count > 0 && <span className="ml-auto font-mono text-[11px]">{s.count}</span>}
              </button>
            ))}
          </nav>
          <SitePane key={site.name} site={site} samples={webhooks.data.samples} />
        </div>
      )}
    </div>
  );
}

function SitePane({ site, samples }: { site: WebhookSite; samples: WebhookSample[] }) {
  const list = useWebhookList(site.name);
  const { clear } = useWebhookActions();
  const [selected, setSelected] = useState<string | null>(null);
  const [dialog, setDialog] = useState<"sample" | "settings" | null>(null);
  const webhooks = list.data ?? [];
  const current = webhooks.find((w) => w.id === selected) ?? webhooks[0];
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-2 border-b px-5 py-2 text-[12.5px]">
        <Address site={site} />
        <Button size="xs" className="ml-auto" onClick={() => setDialog("sample")}>
          <Send data-icon="inline-start" /> {t("Send a sample")}
        </Button>
        <Button size="xs" variant="outline" onClick={() => setDialog("settings")}>
          <Settings2 data-icon="inline-start" /> {t("Settings")}
        </Button>
        <Button
          size="xs"
          variant="ghost"
          disabled={webhooks.length === 0}
          onClick={() => {
            if (window.confirm(t("Forget every webhook of {site}?", { site: site.name })))
              clear.mutate({ site: site.name });
          }}
        >
          {t("Clear")}
        </Button>
      </div>
      {list.isPending ? (
        <Skeleton className="m-5 h-24" />
      ) : list.isError ? (
        <p className="p-5 text-[12.5px] text-destructive">{errorMessage(list.error)}</p>
      ) : !current ? (
        <p className="max-w-xl p-8 text-sm text-muted-foreground">
          {t(
            "No webhooks yet. Share the site in Tunnels and give its public address to the service, or send a sample to try your code now.",
          )}
        </p>
      ) : (
        <div className="flex min-h-0 flex-1">
          <ul aria-label={t("Webhooks")} className="w-72 shrink-0 divide-y overflow-y-auto border-r">
            {webhooks.map((w) => (
              <li key={w.id}>
                <button
                  type="button"
                  aria-current={w.id === current.id}
                  onClick={() => setSelected(w.id)}
                  className={cn(
                    "flex w-full gap-2 px-3 py-2 text-left hover:bg-foreground/5",
                    w.id === current.id && "bg-foreground/[0.07]",
                  )}
                >
                  <Status status={w.status} error={w.error} />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-[12.5px]">{w.event ?? w.path}</span>
                    <span className="block truncate text-[11.5px] text-muted-foreground">
                      {PROVIDERS[w.provider]} · {when(w.at)}
                    </span>
                  </span>
                </button>
              </li>
            ))}
          </ul>
          <Detail key={current.id} summary={current} onSent={setSelected} />
        </div>
      )}
      {dialog === "sample" && (
        <SampleDialog site={site} samples={samples} onClose={() => setDialog(null)} onSent={setSelected} />
      )}
      {dialog === "settings" && <SettingsDialog site={site} onClose={() => setDialog(null)} />}
    </div>
  );
}

function Address({ site }: { site: WebhookSite }) {
  const { navigate } = useUi();
  if (!site.public_url)
    return (
      <Button size="xs" variant="outline" onClick={() => navigate("tools", "tunnels")}>
        {t("Get a public address…")}
      </Button>
    );
  return (
    <>
      <button
        type="button"
        onClick={() => copy(site.public_url ?? "")}
        className="flex min-w-0 items-center gap-1.5 font-mono text-[12px] hover:text-ember"
      >
        <Copy className="size-3.5 shrink-0" />
        <span className="truncate">{site.public_url}</span>
      </button>
      {site.public_blocked && (
        <span className="text-amber">{t("This tunnel asks for an e-mail, so services can't get in.")}</span>
      )}
    </>
  );
}

function Signature({ check }: { check: SignatureCheck }) {
  const variable = check.variable ?? "";
  const [Icon, tone, text] = {
    valid: [ShieldCheck, "text-phosphor", t("Valid signature ({variable})", { variable })] as const,
    invalid: [
      ShieldAlert,
      "text-destructive",
      t("The signature doesn't match {variable}. Is it this endpoint's secret?", { variable }),
    ] as const,
    no_secret: [
      ShieldQuestion,
      "text-amber",
      t("Signature not checked: the site has no secret for this service"),
    ] as const,
    unsigned: [ShieldQuestion, "text-amber", t("It came without a signature")] as const,
    unknown: [ShieldQuestion, "text-muted-foreground", t("LocDev can't check this signature")] as const,
  }[check.state];
  return (
    <p className={cn("flex items-center gap-1.5 text-[12.5px]", tone)}>
      <Icon className="size-3.5 shrink-0" /> {text}
    </p>
  );
}

function Detail({ summary, onSent }: { summary: WebhookSummary; onSent: (id: string) => void }) {
  const version = `${summary.deliveries}/${summary.status}/${summary.error}`;
  const webhook = useWebhook(summary.site, summary.id, version);
  const { replay, clear } = useWebhookActions();
  const [editing, setEditing] = useState(false);
  const w = webhook.data;
  const { site, id } = summary;
  if (!w)
    return webhook.isError ? (
      <p className="p-5 text-[12.5px] text-destructive">{errorMessage(webhook.error)}</p>
    ) : (
      <Skeleton className="m-5 h-24 flex-1" />
    );
  const source = {
    tunnel: t("from the site's public address"),
    local: t("from this computer"),
    sample: t("a LocDev sample"),
    edited: t("an edited one"),
  }[summary.source];
  return (
    // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must take focus to scroll by keyboard
    <section aria-label={t("Webhook")} tabIndex={0} className="min-w-0 flex-1 overflow-y-auto p-5 text-[12.5px]">
      <h2 className="truncate text-sm font-medium">{summary.event ?? PROVIDERS[summary.provider]}</h2>
      <p className="mt-0.5 truncate text-muted-foreground">
        <span className="font-mono">
          {summary.method} {summary.path}
        </span>{" "}
        · {source}
      </p>
      <div className="mt-2">
        <Signature check={w.signature} />
      </div>
      <div className="mt-3 flex flex-wrap gap-2">
        <Button size="xs" disabled={replay.isPending} onClick={() => replay.mutate({ site, id })}>
          <RotateCw data-icon="inline-start" /> {t("Send again")}
        </Button>
        <Button size="xs" variant="outline" onClick={() => setEditing(true)}>
          <Pencil data-icon="inline-start" /> {t("Edit and send")}
        </Button>
        {summary.provider !== "other" && (
          <Button
            size="xs"
            variant="ghost"
            disabled={replay.isPending}
            onClick={() => replay.mutate({ site, id, original: true })}
          >
            {t("Send with the original signature")}
          </Button>
        )}
        <Button
          size="xs"
          variant="ghost"
          className="ml-auto"
          aria-label={t("Delete")}
          onClick={() => clear.mutate({ site, id })}
        >
          <Trash2 />
        </Button>
      </div>

      <h3 className="mt-5 mb-1.5 font-medium">{t("What the site answered")}</h3>
      <ul className="flex flex-col gap-1.5">
        {w.deliveries.map((d) => (
          <li key={d.at}>
            <details>
              <summary className="flex cursor-pointer gap-2">
                <Status status={d.status} error={d.error} />
                <span>{when(d.at)}</span>
                <span className="text-muted-foreground">
                  {d.ms} ms{d.replay && ` · ${t("sent again")}`}
                  {d.signed && ` · ${t("new signature")}`}
                </span>
              </summary>
              <pre
                className="mt-1 max-h-60 overflow-auto rounded-md bg-foreground/5 p-2.5 font-mono text-[11.5px] whitespace-pre-wrap"
                data-selectable
              >
                {d.error ? webhookError(d.error) : d.body ? pretty(d.body) : t("(empty)")}
              </pre>
            </details>
          </li>
        ))}
      </ul>

      <div className="mt-5 mb-1.5 flex items-center justify-between">
        <h3 className="font-medium">{t("Body")}</h3>
        {w.body && (
          <Button size="xs" variant="ghost" onClick={() => copy(w.body ?? "")}>
            <Copy data-icon="inline-start" /> {t("Copy")}
          </Button>
        )}
      </div>
      <pre className="max-h-96 overflow-auto rounded-md bg-foreground/5 p-2.5 font-mono text-[11.5px]" data-selectable>
        {w.body == null ? t("(not text)") : pretty(w.body)}
      </pre>

      <details className="mt-4">
        <summary className="cursor-pointer font-medium">{t("Headers")}</summary>
        <dl className="mt-1.5 font-mono text-[11.5px]" data-selectable>
          {w.headers.map(([name, value]) => (
            <div key={`${name}:${value}`} className="flex gap-2">
              <dt className="shrink-0 text-muted-foreground">{name}</dt>
              <dd className="break-all">{value}</dd>
            </div>
          ))}
        </dl>
      </details>
      {editing && <EditDialog webhook={w} onClose={() => setEditing(false)} onSent={onSent} />}
    </section>
  );
}
