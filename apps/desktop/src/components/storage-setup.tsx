import { ExternalLink, FileCode, FilePlus, PackagePlus } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { InstallDialog } from "@/components/add-packages";
import { CodeView, languageForPath } from "@/components/code-editor";
import { DiffView } from "@/components/git";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import { errorMessage } from "@/hooks/use-daemon";
import { useStorageActions, useStorageSetup } from "@/hooks/use-storage";
import { storageText } from "@/lib/daemon-text";
import { t, tn } from "@/lib/i18n";
import type { PackageSpec } from "@/lib/protocol";
import { openInBrowser } from "@/lib/system";

/** The upload code for the site's framework: reviewed, written, then the official SDK. */
export function StorageSetup({ site, open, onClose }: { site: string; open: boolean; onClose: () => void }) {
  const setup = useStorageSetup(site, open);
  const { apply } = useStorageActions();
  const [installing, setInstalling] = useState<PackageSpec[] | null>(null);
  const plan = setup.data;
  const library = plan?.files.filter((f) => f.library) ?? [];
  const own = plan?.files.filter((f) => !f.library) ?? [];
  return (
    <>
      <Dialog open={open && installing === null} onOpenChange={(next) => !next && onClose()}>
        <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
          <DialogHeader>
            <DialogTitle>{t("Upload code for {site}", { site })}</DialogTitle>
            <DialogDescription>
              {t("It belongs to the project: commit it, and production works without LocDev.")}
            </DialogDescription>
          </DialogHeader>
          {setup.isPending ? (
            <Skeleton className="h-40" />
          ) : !plan ? (
            <p className="text-sm text-destructive">{errorMessage(setup.error)}</p>
          ) : (
            <>
              <p className="text-[13px]">
                {plan.framework && <span className="font-medium">{plan.framework}. </span>}
                {storageText(plan.note)}{" "}
                <button
                  type="button"
                  className="inline-flex items-center gap-1 underline underline-offset-2"
                  onClick={() => void openInBrowser(plan.docs)}
                >
                  {t("Official guide")} <ExternalLink className="size-3" />
                </button>
              </p>
              {library.length > 0 && (
                <details className="text-[12px]">
                  <summary className="cursor-pointer">
                    {tn("{n} file of the storage package", "{n} files of the storage package", library.length)}
                  </summary>
                  {library.map((f) => (
                    <div key={f.path} className="mt-2">
                      <p className="mb-1 font-mono text-muted-foreground">{f.path}</p>
                      <CodeView
                        value={f.content}
                        language={languageForPath(f.path)}
                        ariaLabel={f.path}
                        className="max-h-56"
                      />
                    </div>
                  ))}
                </details>
              )}
              {own.map((f) => {
                const Icon = f.diff === null ? FilePlus : FileCode;
                return (
                  <div key={f.path} className="min-w-0">
                    <p className="mb-1 flex items-center gap-1.5 font-mono text-[12px]">
                      <Icon className="size-3.5 text-muted-foreground" /> {f.path}
                    </p>
                    {f.diff === null ? (
                      <CodeView
                        value={f.content}
                        language={languageForPath(f.path)}
                        ariaLabel={f.path}
                        className="max-h-56"
                      />
                    ) : (
                      <DiffView text={f.diff} />
                    )}
                  </div>
                );
              })}
              {plan.steps.length > 0 && <h4 className="text-[13px] font-medium">{t("What you add yourself")}</h4>}
              {plan.steps.map((s) => (
                <div key={s.text} className="min-w-0 text-[12.5px]">
                  <p>
                    {s.file && <code className="mr-1.5">{s.file}</code>}
                    {storageText(s.text)}
                  </p>
                  {s.code && (
                    <CodeView
                      value={s.code}
                      language={languageForPath(s.file ?? "x.js")}
                      ariaLabel={s.file ?? t("Code to add")}
                      className="mt-1 max-h-56"
                    />
                  )}
                </div>
              ))}
              {plan.packages.length > 0 && plan.registry && (
                <div className="flex flex-wrap items-center gap-3 rounded-lg border px-3 py-2 text-[12.5px]">
                  <span className="min-w-0 flex-1">
                    {t("Official packages it needs:")} <span className="font-mono">{plan.packages.join(", ")}</span>
                  </span>
                  <Button
                    size="xs"
                    variant="outline"
                    onClick={() => setInstalling(plan.packages.map((name) => ({ name })))}
                  >
                    <PackagePlus data-icon="inline-start" /> {t("Review the install")}
                  </Button>
                </div>
              )}
            </>
          )}
          <DialogFooter>
            <Button variant="ghost" onClick={onClose}>
              {t("Close")}
            </Button>
            {plan && plan.files.length > 0 && (
              <Button
                disabled={apply.isPending}
                className="bg-ember text-ember-foreground hover:bg-ember/85"
                onClick={() =>
                  apply.mutate({ name: site, hash: plan.hash }, { onSuccess: () => toast.success(t("Files written")) })
                }
              >
                {t("Write the files")}
              </Button>
            )}
          </DialogFooter>
        </DialogContent>
      </Dialog>
      {plan?.registry && (
        <InstallDialog
          site={site}
          registry={plan.registry}
          packages={installing}
          onClose={() => {
            setInstalling(null);
            void setup.refetch();
          }}
        />
      )}
    </>
  );
}
