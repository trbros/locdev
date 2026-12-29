import { useEffect, useRef } from "react";
import { toast } from "sonner";

import { UpdateOffer } from "@/components/app-update";
import { useNotifications } from "@/hooks/use-daemon";
import { backend, isMock } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import { usePrefs } from "@/lib/prefs";
import { openInBrowser } from "@/lib/system";
import { useUi } from "@/lib/ui-state";

const TOAST = "app-update";
/** After the window opens, so the check doesn't compete with its first data. */
const FIRST = 3_000;
const EVERY = 6 * 3_600_000;
/** The mock always has a new version: it only offers it with `?update`. */
const ENABLED = !isMock || new URLSearchParams(window.location.search).has("update");

/**
 * Every time LocDev opens, every few hours while it's open and as soon as the
 * daemon hears of a new release: offers the new version, or installs it when
 * the user chose that. The offer stays until it's answered; "Later" lasts
 * until LocDev opens again or a newer version is out.
 */
export function useAutoUpdate() {
  const { updateCheck, updateInstall } = usePrefs();
  const { setUpdating } = useUi();
  const notified = useNotifications().data?.notifications.find((n) => n.category === "update")?.id ?? 0;
  const busy = useRef(false);
  /** The last version offered or installed since LocDev opened. */
  const handled = useRef<string | null>(null);

  useEffect(() => {
    if (!updateCheck || !ENABLED) return;
    const run = async () => {
      if (busy.current) return;
      busy.current = true;
      try {
        const update = await backend.appUpdateCheck(null);
        const { version, page } = update;
        if (!version || version === handled.current) return;
        if (updateInstall && update.can_install) {
          await backend.appUpdateInstall(null, false);
          toast.success(t("LocDev {version} is installed", { version }), {
            id: TOAST,
            description: t("It runs after a restart."),
            action: { label: t("Restart"), onClick: () => backend.appRestart(true) },
            duration: Infinity,
          });
        } else {
          toast(t("LocDev {version} is available", { version }), {
            id: TOAST,
            description: (
              <UpdateOffer
                blocked={update.can_install ? null : update.reason}
                onInstall={() => {
                  toast.dismiss(TOAST);
                  setUpdating({ version, tag: null, asksPassword: update.asks_password, page });
                }}
                onPage={() => openInBrowser(page)}
                onLater={() => toast.dismiss(TOAST)}
              />
            ),
            duration: Infinity,
          });
        }
        handled.current = version;
      } catch {
        // Offline, or no release yet: Settings → Updates shows why.
      } finally {
        busy.current = false;
      }
    };
    const first = setTimeout(run, FIRST);
    const again = setInterval(run, EVERY);
    return () => {
      clearTimeout(first);
      clearInterval(again);
    };
  }, [updateCheck, updateInstall, notified, setUpdating]);
}
