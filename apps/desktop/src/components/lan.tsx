// "Open on your phone": a site on the local network, with its QR code. The
// daemon gives the site a port on this computer's address, which reaches
// that site and nothing else, until it's stopped.

import { Copy, ExternalLink, Play, QrCode, Smartphone, Square, WifiOff } from "lucide-react";
import { useEffect } from "react";

import { Section } from "@/components/page";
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
import { useProjectAction, useProjects } from "@/hooks/use-daemon";
import { useLan, useLanStart, useLanStop } from "@/hooks/use-lan";
import { uptime } from "@/lib/format";
import { t, tn } from "@/lib/i18n";
import type { LanShare } from "@/lib/protocol";
import { copyText, openInBrowser } from "@/lib/system";
import { useUi } from "@/lib/ui-state";

/** Always dark on white: many phone cameras don't read inverted codes. */
export function QrImage({ rows, label }: { rows: string[]; label: string }) {
  const quiet = 3;
  const size = rows.length + quiet * 2;
  const path = rows
    .flatMap((row, y) =>
      [...row.matchAll(/1+/g)].map((m) => `M${m.index + quiet} ${y + quiet}h${m[0].length}v1h-${m[0].length}z`),
    )
    .join("");
  return (
    <svg
      viewBox={`0 0 ${size} ${size}`}
      role="img"
      aria-label={label}
      shapeRendering="crispEdges"
      className="size-full"
    >
      <rect width={size} height={size} fill="#fff" />
      <path d={path} fill="#111" />
    </svg>
  );
}

/** Opens the site to the network as it shows: asking for the code is asking for that. */
export function PhoneDialog() {
  const { phone, setPhone } = useUi();
  const projects = useProjects();
  const lan = useLan(phone !== null);
  const start = useLanStart();
  const stop = useLanStop();
  const action = useProjectAction();
  const { mutate, reset } = start;
  useEffect(() => {
    if (phone) mutate(phone);
    else reset();
  }, [phone, mutate, reset]);

  const site = projects.data?.find((p) => p.name === phone);
  const share = lan.data?.shares.find((s) => s.site === phone);
  const [address, ...others] = share?.addresses ?? [];
  const running = site?.process.state === "running";
  const close = () => setPhone(null);

  return (
    <Dialog open={phone !== null} onOpenChange={(open) => !open && close()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Smartphone className="size-4 text-ember" /> {t("Open on your phone")}
          </DialogTitle>
          <DialogDescription>
            {t(
              "Devices on the same Wi-Fi open {site} at this address until you stop it. Nothing goes through the internet.",
              {
                site: site?.domain ?? phone ?? "",
              },
            )}
          </DialogDescription>
        </DialogHeader>

        {start.error ? (
          <p className="text-sm text-destructive">{start.error.message}</p>
        ) : (
          <div className="flex gap-5">
            <div className="flex size-44 shrink-0 items-center justify-center overflow-hidden rounded-lg border bg-well">
              {address ? (
                <QrImage rows={address.qr} label={t("QR code for {url}", { url: address.url })} />
              ) : share ? (
                <WifiOff className="size-7 text-muted-foreground" />
              ) : (
                <QrCode className="size-7 animate-pulse text-muted-foreground" />
              )}
            </div>
            <div className="flex min-w-0 flex-1 flex-col gap-3 text-[13px]">
              {address ? (
                <>
                  <div className="flex items-center gap-1 rounded-md border bg-well/50 py-1 pr-1 pl-3">
                    <span className="min-w-0 flex-1 truncate font-mono text-ember" data-selectable>
                      {address.url}
                    </span>
                    <Button
                      size="icon-xs"
                      variant="ghost"
                      aria-label={t("Copy address")}
                      onClick={() => copyText(address.url)}
                    >
                      <Copy />
                    </Button>
                    <Button
                      size="icon-xs"
                      variant="ghost"
                      aria-label={t("Open")}
                      onClick={() => openInBrowser(address.url)}
                    >
                      <ExternalLink />
                    </Button>
                  </div>
                  {others.length > 0 && (
                    <p className="font-mono text-[11.5px] text-muted-foreground" data-selectable>
                      {t("Other networks:")} {others.map((o) => `${o.url} (${o.interface})`).join(" · ")}
                    </p>
                  )}
                </>
              ) : (
                share && (
                  <p className="text-amber">
                    {t("This computer isn't on a local network. Connect it to the same Wi-Fi as the phone.")}
                  </p>
                )
              )}
              {!running && site && (
                <div className="flex items-center gap-3">
                  <span className="text-amber">{t("The site is stopped.")}</span>
                  <Button
                    size="xs"
                    variant="outline"
                    disabled={!site.command || action.isPending}
                    onClick={() => action.mutate({ action: "start_project", name: site.name })}
                  >
                    <Play data-icon="inline-start" /> {t("Start")}
                  </Button>
                </div>
              )}
              <p className="flex items-center gap-2" role="status">
                <Led tone={share?.devices.length ? "live" : "off"} live={!!share?.devices.length} />
                {share?.devices.length
                  ? t("Opened on {devices}", { devices: share.devices.map((d) => d.ip).join(", ") })
                  : t("Waiting for the phone…")}
              </p>
              <p className="text-[12px] text-muted-foreground">
                {t(
                  "Doesn't open? Use the same Wi-Fi (not a guest network) and allow locdevd on private networks if the firewall asks.",
                )}
              </p>
            </div>
          </div>
        )}

        <DialogFooter>
          {share && (
            <Button
              variant="outline"
              disabled={stop.isPending}
              onClick={() => stop.mutate(share.site, { onSuccess: close })}
            >
              <Square data-icon="inline-start" className="fill-current" /> {t("Stop sharing")}
            </Button>
          )}
          <Button onClick={close}>{t("Done")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

/** Tools → Tunnels: what is open to the network right now. */
export function LanSection() {
  const lan = useLan();
  const projects = useProjects();
  const { setPhone } = useUi();
  const shares = lan.data?.shares ?? [];
  const closed = (projects.data ?? []).filter((p) => p.port && !shares.some((s) => s.site === p.name));

  return (
    <Section title={t("on your network")}>
      <p className="mb-3 max-w-3xl text-[13px] text-muted-foreground">
        {t(
          "See a site running here on your phone or another computer on the same Wi-Fi, hot reload included. Plain HTTP: the camera, service workers and other features browsers keep for HTTPS need a tunnel.",
        )}
      </p>
      {shares.length > 0 && (
        <ul className="mb-3 flex flex-col rounded-lg border">
          {shares.map((share) => (
            <ShareRow key={share.site} share={share} />
          ))}
        </ul>
      )}
      {closed.length > 0 && (
        <div className="flex flex-wrap items-center gap-1.5">
          <Smartphone className="mr-1 size-3.5 text-muted-foreground" />
          {closed.map((p) => (
            <Button key={p.name} size="xs" variant="outline" className="font-mono" onClick={() => setPhone(p.name)}>
              {p.domain}
            </Button>
          ))}
        </div>
      )}
    </Section>
  );
}

function ShareRow({ share }: { share: LanShare }) {
  const stop = useLanStop();
  const { openSite, setPhone } = useUi();
  const url = share.addresses[0]?.url;
  return (
    <li className="flex flex-wrap items-center gap-3 border-b border-dashed px-4 py-2.5 last:border-b-0">
      <Led tone="live" live={share.devices.length > 0} />
      <button
        type="button"
        onClick={() => openSite(share.site)}
        className="font-mono text-sm hover:text-ember hover:underline"
      >
        {share.site}.test
      </button>
      <span className="font-mono text-[12.5px] text-ember" data-selectable>
        {url ?? t("no network")}
      </span>
      <span className="font-mono text-[11px] text-muted-foreground">
        {uptime(share.started_at)}
        {share.devices.length > 0 && ` · ${tn("{n} device", "{n} devices", share.devices.length)}`}
      </span>
      <span className="ml-auto flex gap-1">
        <Button size="sm" variant="ghost" onClick={() => setPhone(share.site)}>
          <QrCode data-icon="inline-start" /> {t("QR code")}
        </Button>
        <Button size="sm" variant="outline" disabled={stop.isPending} onClick={() => stop.mutate(share.site)}>
          <Square data-icon="inline-start" className="fill-current" /> {t("Stop sharing")}
        </Button>
      </span>
    </li>
  );
}
