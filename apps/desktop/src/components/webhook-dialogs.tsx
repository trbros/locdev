import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { useWebhookActions } from "@/hooks/use-webhooks";
import { t } from "@/lib/i18n";
import type { WebhookDetail, WebhookProvider, WebhookSample, WebhookSite } from "@/lib/protocol";

export const PROVIDERS: Record<WebhookProvider, string> = {
  stripe: "Stripe",
  github: "GitHub",
  mercado_pago: "Mercado Pago",
  shopify: "Shopify",
  paddle: "Paddle",
  slack: "Slack",
  standard: "Standard Webhooks",
  other: t("Other"),
};

function Editor({
  path,
  body,
  onPath,
  onBody,
}: {
  path: string;
  body: string;
  onPath: (v: string) => void;
  onBody: (v: string) => void;
}) {
  return (
    <>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="webhook-path">{t("Path on the site")}</Label>
        <Input
          id="webhook-path"
          value={path}
          onChange={(e) => onPath(e.target.value)}
          placeholder="/api/webhook"
          className="font-mono text-[12.5px]"
          required
        />
      </div>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="webhook-body">{t("Body")}</Label>
        <Textarea
          id="webhook-body"
          value={body}
          onChange={(e) => onBody(e.target.value)}
          spellCheck={false}
          className="h-64 resize-none overflow-y-auto font-mono text-[12px] field-sizing-fixed"
        />
      </div>
    </>
  );
}

/** Makes up an event of a service, for a site with no public address. */
export function SampleDialog({
  site,
  samples,
  onClose,
  onSent,
}: {
  site: WebhookSite;
  samples: WebhookSample[];
  onClose: () => void;
  onSent: (id: string) => void;
}) {
  const { send } = useWebhookActions();
  // The service whose secret the site has is the one being worked on.
  const known = site.secrets.find((s) => s.found)?.provider;
  const [index, setIndex] = useState(
    Math.max(
      0,
      samples.findIndex((s) => s.provider === known),
    ),
  );
  const sample = samples[index];
  const pathOf = (s: WebhookSample) => site.paths[s.provider] ?? "";
  const [path, setPath] = useState(pathOf(sample));
  const [body, setBody] = useState(sample.body);
  const options = samples.map((s, i) => ({ value: String(i), label: `${PROVIDERS[s.provider]}: ${s.event}` }));
  const secret = site.secrets.find((s) => s.provider === sample.provider);
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("Send a sample event")}</DialogTitle>
          <DialogDescription>
            {t(
              "No account and no internet needed. The ids are made up: code that asks the service for them won't find them.",
            )}
          </DialogDescription>
        </DialogHeader>
        <form
          className="flex flex-col gap-3 text-[13px]"
          onSubmit={(e) => {
            e.preventDefault();
            send.mutate(
              { site: site.name, provider: sample.provider, event: sample.event, path, body },
              {
                onSuccess: (w) => {
                  onSent(w.summary.id);
                  onClose();
                },
              },
            );
          }}
        >
          <Select
            items={options}
            value={String(index)}
            onValueChange={(v) => {
              const next = samples[Number(v)];
              setIndex(Number(v));
              setBody(next.body);
              if (path === pathOf(sample)) setPath(pathOf(next));
            }}
          >
            <SelectTrigger aria-label={t("Event")} className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {options.map((o) => (
                <SelectItem key={o.value} value={o.value}>
                  {o.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Editor path={path} body={body} onPath={setPath} onBody={setBody} />
          <p className="text-[12.5px] text-muted-foreground">
            {sample.provider === "other"
              ? t("It goes without a signature.")
              : secret?.found
                ? t("Signed with {variable}, from the site's environment.", { variable: secret.variable })
                : t(
                    "It goes unsigned: the site has no secret for this service. Any value works, as LocDev signs with the same one.",
                  )}
          </p>
          <Button type="submit" size="sm" className="self-end" disabled={send.isPending}>
            {t("Send to the site")}
          </Button>
        </form>
      </DialogContent>
    </Dialog>
  );
}

export function EditDialog({
  webhook,
  onClose,
  onSent,
}: {
  webhook: WebhookDetail;
  onClose: () => void;
  onSent: (id: string) => void;
}) {
  const { replay } = useWebhookActions();
  const { site, id } = webhook.summary;
  const [path, setPath] = useState(webhook.summary.path);
  const [body, setBody] = useState(webhook.body ?? "");
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("Edit and send")}</DialogTitle>
          <DialogDescription>{t("The one that arrived stays as it was; this becomes another.")}</DialogDescription>
        </DialogHeader>
        <form
          className="flex flex-col gap-3 text-[13px]"
          onSubmit={(e) => {
            e.preventDefault();
            replay.mutate(
              // A body that isn't text can't be edited here: it goes as it is.
              { site, id, path, body: webhook.body == null ? undefined : body },
              {
                onSuccess: (w) => {
                  onSent(w.summary.id);
                  onClose();
                },
              },
            );
          }}
        >
          <Editor path={path} body={body} onPath={setPath} onBody={setBody} />
          <Button type="submit" size="sm" className="self-end" disabled={replay.isPending}>
            {t("Send to the site")}
          </Button>
        </form>
      </DialogContent>
    </Dialog>
  );
}

const SIGNED = (Object.keys(PROVIDERS) as WebhookProvider[]).filter((p) => p !== "other");

export function SettingsDialog({ site, onClose }: { site: WebhookSite; onClose: () => void }) {
  const { settings } = useWebhookActions();
  const [paths, setPaths] = useState((site.settings.paths ?? []).join("\n"));
  const [names, setNames] = useState<Partial<Record<WebhookProvider, string>>>(site.settings.secrets ?? {});
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>{t("Webhook settings")}</DialogTitle>
          <DialogDescription>
            {t(
              "LocDev reads the signing secrets from the site's environment when it needs them, and never keeps them.",
            )}
          </DialogDescription>
        </DialogHeader>
        <form
          className="flex flex-col gap-4 text-[13px]"
          onSubmit={(e) => {
            e.preventDefault();
            const secrets = Object.fromEntries(
              Object.entries(names)
                .map(([k, v]) => [k, v.trim()])
                .filter(([, v]) => v),
            );
            const list = paths.split("\n").map((p) => p.trim());
            settings.mutate(
              { site: site.name, settings: { paths: list.filter(Boolean), secrets } },
              { onSuccess: onClose },
            );
          }}
        >
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="webhook-paths">{t("Also keep every request to these paths")}</Label>
            <Textarea
              id="webhook-paths"
              value={paths}
              onChange={(e) => setPaths(e.target.value)}
              placeholder="/hooks/pix"
              className="min-h-16 font-mono text-[12.5px]"
            />
            <p className="text-[12px] text-muted-foreground">
              {t("One per line. Only for services LocDev doesn't recognize by their headers.")}
            </p>
          </div>
          <fieldset className="flex flex-col gap-1.5">
            <legend className="mb-1.5 font-medium">{t("Variable with each signing secret")}</legend>
            {SIGNED.map((p) => {
              const secret = site.secrets.find((s) => s.provider === p);
              return (
                <label key={p} className="flex items-center gap-3">
                  <span className="w-36 shrink-0 text-muted-foreground">{PROVIDERS[p]}</span>
                  <Input
                    value={names[p] ?? ""}
                    onChange={(e) => setNames({ ...names, [p]: e.target.value })}
                    placeholder={secret?.found ? secret.variable : t("not found")}
                    className="h-7 font-mono text-[12px]"
                  />
                </label>
              );
            })}
          </fieldset>
          <Button type="submit" size="sm" className="self-end" disabled={settings.isPending}>
            {t("Save")}
          </Button>
        </form>
      </DialogContent>
    </Dialog>
  );
}
