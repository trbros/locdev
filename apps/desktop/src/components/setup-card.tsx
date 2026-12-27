// What is left to set up on this computer, on the dashboard until it's done
// or dismissed: the first minutes of someone new, often coming from Laragon
// or Herd. The same facts as `locdev doctor`, with the buttons that fix them.

import { Check as Done, FolderSearch, Globe, Lock, type LucideIcon, Plug, X } from "lucide-react";
import { type ReactNode, useState } from "react";

import { SystemDialog } from "@/components/system-dialog";
import { Button } from "@/components/ui/button";
import { type SystemChange, useDoctor, useStatus } from "@/hooks/use-daemon";
import { useParkSet } from "@/hooks/use-park";
import { isMock } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import type { Check } from "@/lib/protocol";
import { useUi } from "@/lib/ui-state";
import { cn } from "@/lib/utils";

const DISMISSED = "locdev.setup.dismissed";

function wasDismissed() {
  // The mock's machine isn't fully set up: only `?setup` shows the card.
  if (isMock) return !new URLSearchParams(window.location.search).has("setup");
  try {
    return localStorage.getItem(DISMISSED) === "1";
  } catch {
    return false;
  }
}

/** The button that does what a check's remedy says, when the app can. */
export function CheckFix({ check }: { check: Check }) {
  const [change, setChange] = useState<SystemChange | null>(null);
  const park = useParkSet();
  if (check.level === "ok") return null;
  const target =
    check.remedy === "locdev dns install" ? "dns" : check.remedy === "locdev tls trust" ? "tls" : undefined;
  if (target) {
    return (
      <>
        <Button size="sm" variant="outline" onClick={() => setChange({ target, action: "install" })}>
          {t("Set up")}
        </Button>
        <SystemDialog change={change} onClose={() => setChange(null)} />
      </>
    );
  }
  const folder = check.id.startsWith("import-") && check.folder;
  if (!folder) return null;
  return (
    <Button size="sm" variant="outline" disabled={park.isPending} onClick={() => park.mutate({ path: folder })}>
      {t("Add these sites")}
    </Button>
  );
}

export function SetupCard() {
  const status = useStatus();
  const doctor = useDoctor();
  const { navigate } = useUi();
  const [dismissed, setDismissed] = useState(wasDismissed);
  const s = status.data;
  const checks = doctor.data;
  if (dismissed || !s || !checks) return null;

  const check = (id: string) => checks.find((c) => c.id === id);
  const resolver = check("resolver");
  const ca = check("ca");
  const ports = [check("port-80"), check("port-443")].filter((c) => c !== undefined);
  const busy = ports.filter((c) => c.level === "warn" || c.level === "error");
  const imports = checks.filter((c) => c.id.startsWith("import-") && c.folder);

  const steps: { id: string; icon: LucideIcon; title: string; detail: string; done: boolean; action?: ReactNode }[] =
    [];
  if (s.dns.enabled && s.dns.backend !== "unsupported") {
    const done = s.dns.routing === "locdev";
    steps.push({
      id: "dns",
      icon: Globe,
      title: t(".test addresses"),
      detail: done
        ? t("shop.test opens the site in this computer's browsers.")
        : t("Lets this computer open shop.test. Until then, sites answer at shop.localhost."),
      done,
      action: resolver && <CheckFix check={resolver} />,
    });
  }
  if (s.tls.enabled && s.tls.port) {
    steps.push({
      id: "tls",
      icon: Lock,
      title: t("HTTPS without warnings"),
      detail: s.tls.trusted
        ? t("Browsers trust the certificates of your sites.")
        : t("Makes browsers trust the certificates LocDev creates for your sites."),
      done: s.tls.trusted,
      action: ca && <CheckFix check={ca} />,
    });
  }
  steps.push({
    id: "ports",
    icon: Plug,
    title: t("Ports 80 and 443"),
    detail: busy.length
      ? t("Another program is using them, so addresses need a port number for now.")
      : t("Free for LocDev: addresses don't need a port number."),
    done: busy.length === 0,
    action: (
      <Button size="sm" variant="outline" onClick={() => navigate("tools", "doctor")}>
        {t("See which")}
      </Button>
    ),
  });
  for (const found of imports) {
    steps.push({
      id: found.id,
      icon: FolderSearch,
      title: t("Your sites from {tool}", { tool: found.label.replace(/^Sites from /, "") }),
      detail: t("LocDev can serve {folder} too. The files stay where they are.", { folder: found.folder! }),
      done: false,
      action: <CheckFix check={found} />,
    });
  }
  const left = steps.filter((step) => !step.done).length;
  if (!left) return null;

  const dismiss = () => {
    try {
      localStorage.setItem(DISMISSED, "1");
    } catch {
      // No storage: gone until the next launch.
    }
    setDismissed(true);
  };

  return (
    <section aria-label={t("Get this computer ready")} className="rounded-xl border bg-card/40">
      <header className="flex items-center gap-3 border-b px-4 py-2.5">
        <h2 className="text-sm font-medium">{t("Get this computer ready")}</h2>
        <span className="font-mono text-[11px] text-muted-foreground">
          {t("{done} of {total} done", { done: steps.length - left, total: steps.length })}
        </span>
        <Button size="icon-xs" variant="ghost" className="ml-auto" aria-label={t("Hide these steps")} onClick={dismiss}>
          <X />
        </Button>
      </header>
      <ul>
        {steps.map(({ id, icon: Icon, title, detail, done, action }) => (
          <li key={id} className="flex items-center gap-3 border-b border-dashed px-4 py-2.5 last:border-b-0">
            {done ? (
              <Done className="size-4 shrink-0 text-phosphor" aria-label={t("Done")} />
            ) : (
              <Icon className="size-4 shrink-0 text-ember" aria-hidden />
            )}
            <div className="min-w-0 flex-1">
              <div className={cn("text-[13.5px]", done && "text-muted-foreground")}>{title}</div>
              <div className="text-[12.5px] wrap-break-word text-muted-foreground">{detail}</div>
            </div>
            {!done && action}
          </li>
        ))}
      </ul>
    </section>
  );
}
