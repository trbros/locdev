import { useEffect, useRef } from "react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { useAppInfo, useDaemonControl, useStatus } from "@/hooks/use-daemon";
import { t } from "@/lib/i18n";
import { isNewer } from "@/lib/protocol";

const TOAST = "outdated-daemon";

/**
 * Installing a package over LocDev leaves the old daemon running, and what is
 * new in the app fails against it. Says so on any page, once per daemon; never
 * restarts by itself, because that stops the sites.
 */
export function useOutdatedDaemon() {
  const running = useStatus().data?.version;
  const bundled = useAppInfo().data?.bundled_daemon;
  const { restart } = useDaemonControl();
  const latest = useRef(restart.mutate);
  latest.current = restart.mutate;
  const outdated = !!running && !!bundled && isNewer(bundled, running);

  useEffect(() => {
    if (!outdated) return;
    toast.warning(t("LocDev was updated, but the old daemon is still running"), {
      id: TOAST,
      // The buttons go under the text: beside it, they leave it no room.
      description: (
        <>
          {t(
            "The daemon running is {running}; this app ships {bundled}. New features fail until it restarts. The restart stops the sites; the ones with auto start come back by themselves.",
            { running, bundled },
          )}
          <span className="mt-2.5 flex flex-wrap gap-2">
            <Button
              size="sm"
              onClick={() => {
                toast.dismiss(TOAST);
                latest.current();
              }}
            >
              {t("Restart the daemon")}
            </Button>
            <Button size="sm" variant="ghost" onClick={() => toast.dismiss(TOAST)}>
              {t("Not now")}
            </Button>
          </span>
        </>
      ),
      duration: Infinity,
    });
  }, [outdated, running, bundled]);

  // Restarted some other way (Settings, the terminal): nothing left to say.
  useEffect(() => {
    if (running && !outdated) toast.dismiss(TOAST);
  }, [running, outdated]);
}
