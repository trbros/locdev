// Tools → Local ports: what already runs on this computer outside LocDev (a
// Docker container, a server in a terminal), at a .test address with HTTPS.

import { useState } from "react";
import { Copy, EthernetPort, ExternalLink, Plus, Trash2 } from "lucide-react";

import { Page, Section, useCrumbs } from "@/components/page";
import { Led } from "@/components/status";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { Skeleton } from "@/components/ui/skeleton";
import { errorMessage } from "@/hooks/use-daemon";
import { useForwardAsk, useForwardRemove, useForwards, useForwardSet } from "@/hooks/use-forward";
import { t, tn } from "@/lib/i18n";
import { subById, viewById } from "@/lib/nav";
import type { ForwardView, OpenPort } from "@/lib/protocol";
import { copyText, openInBrowser } from "@/lib/system";

/** What the dialog starts from; the port is empty when typed by hand. */
interface Draft {
  port: string;
  name: string;
}

export function PortsView() {
  const view = viewById("tools");
  const sub = subById(view, "ports")!;
  const crumbs = useCrumbs(view, sub);
  const status = useForwards();
  const [draft, setDraft] = useState<Draft | null>(null);
  const [others, setOthers] = useState(false);

  const forwards = status.data?.forwards ?? [];
  const open = (status.data?.open ?? []).filter((o) => !forwards.some((f) => f.port === o.port));
  const web = open.filter((o) => o.web);
  const rest = open.filter((o) => !o.web);
  const name = (o: OpenPort) => setDraft({ port: String(o.port), name: o.suggested });

  return (
    <Page view={view} title={sub.label} description={sub.description} crumbs={crumbs} wide>
      <div className="flex flex-col gap-8">
        <p className="max-w-3xl text-[13px] text-muted-foreground">
          {t(
            "Keep starting your containers and servers the way you do today: LocDev only puts an address in front of their port. The number works by itself, as in https://8001.test, and a name makes it easier to remember.",
          )}
        </p>

        <Section
          title={t("your addresses")}
          aside={
            <Button size="sm" variant="outline" onClick={() => setDraft({ port: "", name: "" })}>
              <Plus data-icon="inline-start" /> {t("New address")}
            </Button>
          }
        >
          {status.isPending ? (
            <Skeleton className="h-24" />
          ) : status.isError ? (
            <p className="text-[13px] text-destructive">{errorMessage(status.error)}</p>
          ) : forwards.length === 0 ? (
            <div className="flex flex-col items-center gap-2 rounded-lg border border-dashed px-6 py-10 text-center">
              <EthernetPort className="size-6 text-muted-foreground" />
              <p className="text-sm">{t("No port has a name yet")}</p>
              <p className="max-w-md text-[13px] text-muted-foreground">
                {t("Pick one of the open ports below, or add one that isn't running yet.")}
              </p>
            </div>
          ) : (
            <ul className="flex flex-col rounded-lg border">
              {forwards.map((f) => (
                <ForwardRow key={f.name} forward={f} />
              ))}
            </ul>
          )}
        </Section>

        <Section title={t("open on this computer")}>
          {status.isPending ? (
            <Skeleton className="h-32" />
          ) : (
            <>
              {web.length > 0 ? (
                <ul className="flex flex-col rounded-lg border">
                  {web.map((o) => (
                    <PortRow key={o.port} open={o} onName={() => name(o)} />
                  ))}
                </ul>
              ) : (
                <p className="text-[13px] text-muted-foreground">
                  {t("No web server is running outside LocDev right now. This list updates by itself.")}
                </p>
              )}
              {rest.length > 0 && (
                <Button
                  size="sm"
                  variant="ghost"
                  className="mt-2 self-start"
                  aria-expanded={others}
                  onClick={() => setOthers(!others)}
                >
                  {others
                    ? t("Hide databases and system services")
                    : t("Show databases and system services ({n})", { n: rest.length })}
                </Button>
              )}
              {others && rest.length > 0 && (
                <ul className="mt-2 flex flex-col rounded-lg border">
                  {rest.map((o) => (
                    <PortRow key={o.port} open={o} onName={() => name(o)} />
                  ))}
                </ul>
              )}
            </>
          )}
        </Section>

        {status.data && <AskSetting ask={status.data.ask} skipped={status.data.skipped} />}
      </div>
      {draft && <NameDialog draft={draft} onClose={() => setDraft(null)} />}
    </Page>
  );
}

function AskSetting({ ask, skipped }: { ask: boolean; skipped: number }) {
  const set = useForwardAsk();
  return (
    <Section title={t("new servers")}>
      <label className="flex items-start gap-3 py-1.5">
        <Switch
          checked={ask}
          disabled={set.isPending}
          onCheckedChange={(enabled) => set.mutate(enabled)}
          className="mt-0.5 data-checked:bg-ember"
        />
        <span>
          <span className="block text-sm">{t("Ask when a server appears")}</span>
          <span className="block max-w-2xl text-[12.5px] text-muted-foreground">
            {t(
              "When a container or a server in one of your project folders starts answering, LocDev opens and asks if you want an address for it.",
            )}
          </span>
        </span>
      </label>
      {ask && skipped > 0 && (
        <p className="flex flex-wrap items-center gap-2 text-[12.5px] text-muted-foreground">
          {tn("{n} server is never asked about.", "{n} servers are never asked about.", skipped)}
          <Button size="sm" variant="outline" disabled={set.isPending} onClick={() => set.mutate(true)}>
            {t("Ask about them again")}
          </Button>
        </p>
      )}
    </Section>
  );
}

const ROW = "flex flex-wrap items-center gap-x-3 gap-y-1 border-b border-dashed px-4 py-2.5 last:border-b-0";

function Address({ url, label }: { url: string; label: string }) {
  return (
    <>
      <Button
        size="icon-xs"
        variant="ghost"
        aria-label={t("Copy {address}", { address: label })}
        onClick={() => copyText(url)}
      >
        <Copy />
      </Button>
      <Button
        size="icon-xs"
        variant="ghost"
        aria-label={t("Open {address}", { address: label })}
        onClick={() => openInBrowser(url)}
      >
        <ExternalLink />
      </Button>
    </>
  );
}

function ForwardRow({ forward }: { forward: ForwardView }) {
  const remove = useForwardRemove();
  return (
    <li className={ROW}>
      <Led tone={forward.listening ? "live" : "off"} live={forward.listening} />
      <span className="font-mono text-sm" data-selectable>
        {forward.domain}
      </span>
      <span className="font-mono text-[11.5px] text-muted-foreground">
        → {forward.port}
        {forward.source && ` · ${forward.source}`}
      </span>
      {!forward.listening && (
        <span className="text-[12.5px] text-muted-foreground">{t("nothing is running on this port")}</span>
      )}
      <span className="ml-auto flex items-center gap-1">
        {forward.url && <Address url={forward.url} label={forward.domain} />}
        <Button
          size="icon-xs"
          variant="ghost"
          disabled={remove.isPending}
          aria-label={t("Remove {address}", { address: forward.domain })}
          onClick={() => remove.mutate(forward.name)}
        >
          <Trash2 />
        </Button>
      </span>
    </li>
  );
}

function PortRow({ open, onName }: { open: OpenPort; onName: () => void }) {
  return (
    <li className={ROW}>
      <span className="w-14 font-mono text-sm">{open.port}</span>
      <span className="text-[13px]">{open.container ?? open.process ?? t("another user's program")}</span>
      <span className="font-mono text-[11.5px] text-muted-foreground">
        {open.container ? `Docker · ${open.image}` : ""}
      </span>
      <span className="ml-auto flex items-center gap-1">
        {open.url && (
          <>
            <span className="mr-1 font-mono text-[12px] text-muted-foreground" data-selectable>
              {open.url.replace(/^https?:\/\//, "")}
            </span>
            <Address url={open.url} label={open.url.replace(/^https?:\/\//, "")} />
          </>
        )}
        <Button
          size="sm"
          variant="outline"
          onClick={onName}
          aria-label={t("Give it a name: port {port}", { port: open.port })}
        >
          {t("Give it a name")}
        </Button>
      </span>
    </li>
  );
}

function NameDialog({ draft, onClose }: { draft: Draft; onClose: () => void }) {
  const set = useForwardSet();
  const [port, setPort] = useState(draft.port);
  const [name, setName] = useState(draft.name);
  const number = Number(port);
  const valid = /^\d+$/.test(port) && number >= 1 && number <= 65535 && name.trim() !== "";

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          className="contents"
          onSubmit={(e) => {
            e.preventDefault();
            if (valid) set.mutate({ port: number, name: name.trim().toLowerCase() }, { onSuccess: onClose });
          }}
        >
          <DialogHeader>
            <DialogTitle>{t("An address for a port")}</DialogTitle>
            <DialogDescription>
              {t("What runs there isn't changed, and the address stays after it stops.")}
            </DialogDescription>
          </DialogHeader>
          <label className="flex flex-col gap-1.5 text-sm">
            <span className="text-muted-foreground">{t("Port")}</span>
            <Input
              value={port}
              onChange={(e) => setPort(e.target.value.trim())}
              inputMode="numeric"
              placeholder="8001"
              autoFocus={!draft.port}
              className="font-mono"
            />
          </label>
          <label className="flex flex-col gap-1.5 text-sm">
            <span className="text-muted-foreground">{t("Name")}</span>
            <span className="flex items-center gap-2">
              <Input
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="shop"
                autoFocus={!!draft.port}
                spellCheck={false}
                className="font-mono"
              />
              <span className="font-mono text-muted-foreground">.test</span>
            </span>
          </label>
          {set.error && <p className="text-[12.5px] text-destructive">{errorMessage(set.error)}</p>}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={onClose}>
              {t("Cancel")}
            </Button>
            <Button
              type="submit"
              disabled={!valid || set.isPending}
              className="bg-ember text-ember-foreground hover:bg-ember/85"
            >
              {t("Create address")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
