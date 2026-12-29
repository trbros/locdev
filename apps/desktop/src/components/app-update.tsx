import { ArrowDownToLine, ExternalLink } from "lucide-react";
import { useEffect } from "react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Progress } from "@/components/ui/progress";
import { errorMessage } from "@/hooks/use-daemon";
import { useAppInstall } from "@/hooks/use-updates";
import { t } from "@/lib/i18n";
import type { AppUpdateProgress } from "@/lib/protocol";
import { openInBrowser } from "@/lib/system";
import { type AppUpdating, useUi } from "@/lib/ui-state";

/** Why this copy can't replace itself (codes from the shell). */
export const REASON: Record<string, string> = {
  development_build: t("This is a development build; updates are for installed copies."),
  unknown_install: t(
    "This copy wasn't installed from LocDev's package or AppImage: download the new version from the release page.",
  ),
};

export const PASSWORD = t("Installing asks for your password: the new package goes in like the one you installed.");
export const SITES = t("Your running sites stop during the update and start again after it.");

/** What the toast about a new version says under its title. */
export function UpdateOffer({
  blocked,
  onInstall,
  onPage,
  onLater,
}: {
  blocked: string | null;
  onInstall: () => void;
  onPage: () => void;
  onLater: () => void;
}) {
  return (
    <>
      {blocked ? REASON[blocked] : SITES}
      <span className="mt-2.5 flex flex-wrap gap-2">
        {blocked ? (
          <Button size="sm" onClick={onPage}>
            <ExternalLink /> {t("Release page")}
          </Button>
        ) : (
          <Button size="sm" onClick={onInstall}>
            <ArrowDownToLine /> {t("Update now")}
          </Button>
        )}
        <Button size="sm" variant="ghost" onClick={onLater}>
          {t("Later")}
        </Button>
      </span>
    </>
  );
}

function stageText(progress: AppUpdateProgress | null) {
  if (progress?.stage === "stopping") return t("Stopping the sites and the daemon…");
  if (progress?.stage === "installing") return t("Installing…");
  return t("Downloading and checking the signature…");
}

/** Installs the version it's given as soon as it opens; LocDev then restarts. */
function Updating({ update, onClose }: { update: AppUpdating; onClose: () => void }) {
  const { install, progress } = useAppInstall();
  const { mutate } = install;
  // On the next tick, so React's second mount in development doesn't start two.
  useEffect(() => {
    const start = setTimeout(() => mutate(update.tag));
    return () => clearTimeout(start);
  }, [mutate, update.tag]);

  const downloading = !progress || progress.stage === "downloading";
  const percent =
    downloading && progress?.total ? Math.min(100, Math.round((progress.downloaded / progress.total) * 100)) : null;

  return (
    <DialogContent showCloseButton={false} className="sm:max-w-lg">
      <DialogHeader>
        <DialogTitle>
          {install.isError ? t("The update failed") : t("Updating to LocDev {version}", { version: update.version })}
        </DialogTitle>
        <DialogDescription>
          {install.isError
            ? t("LocDev {version} was not installed. Your sites go back to how they were.", {
                version: update.version,
              })
            : `${SITES} ${t("LocDev closes and opens again by itself.")}`}
        </DialogDescription>
      </DialogHeader>
      {install.isError ? (
        <p className="text-[13px] break-words text-destructive" data-selectable>
          {errorMessage(install.error)}
        </p>
      ) : (
        <div>
          <div className="flex justify-between text-[13px] text-muted-foreground" aria-live="polite">
            <span>{install.isSuccess ? t("Opening LocDev again…") : stageText(progress)}</span>
            {percent !== null && <span className="font-mono tabular-nums">{percent}%</span>}
          </div>
          <Progress value={percent} className="mt-2 **:data-[slot=progress-indicator]:bg-ember" />
          {update.asksPassword && <p className="mt-3 text-[13px] text-muted-foreground">{PASSWORD}</p>}
        </div>
      )}
      {install.isError && (
        <DialogFooter>
          <Button variant="ghost" onClick={() => openInBrowser(update.page)}>
            <ExternalLink /> {t("Release page")}
          </Button>
          <Button variant="outline" onClick={onClose}>
            {t("Close")}
          </Button>
          <Button onClick={() => mutate(update.tag)}>{t("Try again")}</Button>
        </DialogFooter>
      )}
    </DialogContent>
  );
}

/** The update the user started, over any page. It can't be dismissed midway. */
export function AppUpdateDialog() {
  const { updating, setUpdating } = useUi();
  return (
    <Dialog open={!!updating}>
      {updating && <Updating key={updating.version} update={updating} onClose={() => setUpdating(null)} />}
    </Dialog>
  );
}
