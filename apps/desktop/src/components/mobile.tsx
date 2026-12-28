// Settings → Phone: turn the app's access on, pair a phone with a code, and
// what each paired one may do.

import { QrCode, Smartphone, Trash2, WifiOff } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";

import { QrImage } from "@/components/lan";
import { Section } from "@/components/page";
import { Led } from "@/components/status";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { SwitchField } from "@/components/ui/switch-field";
import { useMobile, useMobileAsk } from "@/hooks/use-mobile";
import { uptime } from "@/lib/format";
import { t } from "@/lib/i18n";
import type { MobileDevice, MobilePairing } from "@/lib/protocol";

const FULL_HINT = t(
  "Edit files, run commands, update packages and use Git, as you do here. Turn it on only for a phone of yours.",
);

function Pairing({ pairing, onCancel }: { pairing: MobilePairing; onCancel: () => void }) {
  const [address, ...others] = pairing.addresses;
  const ip = (url: string) => url.split("/")[3];
  const left = Math.max(1, Math.ceil((pairing.expires_at - Date.now()) / 60_000));
  if (!address)
    return (
      <p className="flex items-center gap-2 text-[13px] text-amber">
        <WifiOff className="size-4" />
        {t("This computer isn't on a local network. Connect it to the same Wi-Fi as the phone.")}
      </p>
    );
  return (
    <div className="flex gap-5 rounded-lg border bg-well/40 p-4">
      <div className="size-52 shrink-0 overflow-hidden rounded-lg border">
        <QrImage rows={address.qr} label={t("Pairing QR code")} />
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-3 text-[13px]">
        <p>{t("Open the LocDev app on the phone, on the same Wi-Fi, and scan the code.")}</p>
        <p className="text-muted-foreground">{t("Or choose to type the code and enter:")}</p>
        <dl className="grid grid-cols-[auto_1fr] items-baseline gap-x-4 gap-y-1">
          <dt className="text-muted-foreground">{t("Address")}</dt>
          <dd className="font-mono" data-selectable>
            {ip(address.url)}
            {others.map((o) => (
              <span key={o.url} className="text-muted-foreground">
                {" · "}
                {ip(o.url)} ({o.interface})
              </span>
            ))}
          </dd>
          <dt className="text-muted-foreground">{t("Code")}</dt>
          <dd className="font-mono text-xl tracking-[0.2em] text-ember" data-selectable>
            {pairing.code}
          </dd>
          <dt className="text-muted-foreground">{t("The phone shows")}</dt>
          <dd className="font-mono">{pairing.pin}</dd>
        </dl>
        <p className="text-[12px] text-muted-foreground">
          {pairing.full ? t("Full access.") : t("Sees, starts and stops only.")}{" "}
          {t("For one phone, for {minutes} min.", { minutes: left })}
        </p>
        <Button size="sm" variant="outline" className="self-start" onClick={onCancel}>
          {t("Cancel")}
        </Button>
      </div>
    </div>
  );
}

function Device({
  device,
  busy,
  onFull,
  onRemove,
}: {
  device: MobileDevice;
  busy: boolean;
  onFull: (full: boolean) => void;
  onRemove: () => void;
}) {
  const [removing, setRemoving] = useState(false);
  return (
    <li className="flex items-center gap-4 border-b py-3 last:border-0">
      <Smartphone className="size-4 shrink-0 text-muted-foreground" />
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm">{device.name}</p>
        <p className="flex items-center gap-2 text-[12px] text-muted-foreground">
          {device.online ? (
            <>
              <Led tone="live" /> {t("connected")}
            </>
          ) : (
            t("seen {time} ago", { time: uptime(device.last_seen) })
          )}
        </p>
      </div>
      <SwitchField
        className="flex items-center gap-2 text-[13px]"
        switchClassName="data-checked:bg-ember"
        checked={device.full}
        disabled={busy}
        onCheckedChange={onFull}
      >
        {t("Full access")}
        <span className="sr-only"> {device.name}</span>
      </SwitchField>
      {removing ? (
        <span className="flex gap-1.5">
          <Button size="sm" variant="destructive" disabled={busy} onClick={onRemove}>
            {t("Unpair")}
          </Button>
          <Button size="sm" variant="ghost" onClick={() => setRemoving(false)}>
            {t("Keep")}
          </Button>
        </span>
      ) : (
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label={t("Unpair {name}", { name: device.name })}
          onClick={() => setRemoving(true)}
        >
          <Trash2 />
        </Button>
      )}
    </li>
  );
}

export function MobileSettings() {
  const { data, error } = useMobile();
  const ask = useMobileAsk();
  const [full, setFull] = useState(false);
  const known = useRef<Set<string> | null>(null);

  // The code on the screen did its job.
  useEffect(() => {
    if (!data) return;
    for (const device of data.devices) {
      if (known.current && !known.current.has(device.id)) {
        toast.success(t("{name} is paired", { name: device.name }));
      }
    }
    known.current = new Set(data.devices.map((d) => d.id));
  }, [data]);

  if (error) return <p className="text-sm text-destructive">{error.message}</p>;
  if (!data) return <Skeleton className="h-48" />;

  return (
    <>
      <p className="text-[13px] text-muted-foreground">
        {t(
          "The LocDev app connects straight to this computer over your network, encrypted. Nothing goes through the internet, and only paired phones get in.",
        )}
      </p>
      <Section title={t("access")}>
        <SwitchField
          className="flex items-start gap-3 py-1.5"
          switchClassName="mt-0.5 data-checked:bg-ember"
          checked={data.enabled}
          disabled={ask.isPending}
          onCheckedChange={(enabled) => ask.mutate({ type: "mobile_enable", enabled })}
        >
          <span>
            <span className="block text-sm">{t("Let paired phones connect")}</span>
            <span className="block text-[12.5px] text-muted-foreground">
              {t("Listens on port {port} of your local network while it's on.", { port: data.port })}
            </span>
          </span>
        </SwitchField>
        {data.error && <p className="pt-2 text-[13px] text-destructive">{data.error}</p>}
      </Section>
      {data.enabled && !data.error && (
        <Section title={t("pair a phone")}>
          {data.pairing ? (
            <Pairing pairing={data.pairing} onCancel={() => ask.mutate({ type: "mobile_pair_cancel" })} />
          ) : (
            <>
              <SwitchField
                className="flex items-start gap-3 py-1.5"
                switchClassName="mt-0.5 data-checked:bg-ember"
                checked={full}
                onCheckedChange={setFull}
              >
                <span>
                  <span className="block text-sm">{t("Full access")}</span>
                  <span className="block text-[12.5px] text-muted-foreground">{FULL_HINT}</span>
                </span>
              </SwitchField>
              <Button
                size="sm"
                className="mt-3 self-start"
                disabled={ask.isPending}
                onClick={() => ask.mutate({ type: "mobile_pair", full })}
              >
                <QrCode data-icon="inline-start" /> {t("Show the code")}
              </Button>
            </>
          )}
        </Section>
      )}
      {data.devices.length > 0 && (
        <Section title={t("paired phones")}>
          <ul>
            {data.devices.map((device) => (
              <Device
                key={device.id}
                device={device}
                busy={ask.isPending}
                onFull={(value) => ask.mutate({ type: "mobile_access", id: device.id, full: value })}
                onRemove={() => ask.mutate({ type: "mobile_remove", id: device.id })}
              />
            ))}
          </ul>
        </Section>
      )}
    </>
  );
}
