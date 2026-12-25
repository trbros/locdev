import { Download } from "lucide-react";

import { Section } from "@/components/page";
import { Button } from "@/components/ui/button";
import { useRuntimeActions, useRuntimes } from "@/hooks/use-daemon";
import { t } from "@/lib/i18n";
import { type InstallJob, type ProjectView, type ResolvedRuntime, RUNTIME_LABEL } from "@/lib/protocol";

const installing = (job: InstallJob | null | undefined) => !!job && job.state !== "done" && job.state !== "failed";

/** What a site runs with and why, and the versions it asks for that aren't here. */
export function SiteRuntimes({ site }: { site: ProjectView }) {
  const runtimes = useRuntimes();
  const { install } = useRuntimeActions();
  const jobOf = (r: ResolvedRuntime) => runtimes.data?.find((x) => x.kind === r.kind)?.job;
  const missing = site.runtimes.filter((r) => r.install);
  const idle = missing.filter((r) => !installing(jobOf(r)));

  return (
    <Section
      title={t("runtimes")}
      aside={
        missing.length > 1 && (
          <Button
            size="xs"
            variant="outline"
            disabled={!idle.length}
            onClick={() => idle.forEach((r) => install.mutate({ kind: r.kind, version: r.install! }))}
          >
            <Download data-icon="inline-start" /> {t("Install the {n} missing", { n: missing.length })}
          </Button>
        )
      }
    >
      {site.runtimes.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          {t("No pins, version files or defaults: the site uses what's first on your PATH.")}
        </p>
      ) : (
        <ul>
          {site.runtimes.map((r) => (
            <li key={r.kind} className="flex items-center gap-3 border-b border-dashed py-2 text-sm last:border-b-0">
              <span className="w-24 shrink-0 text-muted-foreground">{RUNTIME_LABEL[r.kind]}</span>
              <span className="min-w-0 flex-1 truncate font-mono text-[12.5px]">
                {r.version ? (
                  <>
                    {r.version.version}
                    {r.version.source === "system" && (
                      <span className="text-muted-foreground"> · {r.version.origin}</span>
                    )}
                    {r.version.support?.state === "eol" && (
                      <span className="text-destructive"> {t("· end-of-life")}</span>
                    )}
                    {r.unmet && (
                      <span className="block text-[11.5px] whitespace-normal text-amber">
                        {r.unmet.file} {t("wants")} {r.unmet.constraint}
                      </span>
                    )}
                  </>
                ) : (
                  // Pinned, the site can't start without it; asked for, it can.
                  <span className={r.pinned ? "text-destructive" : "text-amber"}>
                    {t("{requested} not installed", { requested: r.requested })}
                  </span>
                )}
              </span>
              <span className="shrink-0 font-mono text-[11px] text-muted-foreground">
                {r.from === "default"
                  ? t("default {value}", { value: r.requested })
                  : r.from === "projects.toml"
                    ? t("pin {value}", { value: r.requested })
                    : r.from}
              </span>
              {r.install && (
                <InstallButton
                  runtime={r}
                  job={jobOf(r)}
                  onInstall={() => install.mutate({ kind: r.kind, version: r.install! })}
                />
              )}
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

function InstallButton({
  runtime,
  job,
  onInstall,
}: {
  runtime: ResolvedRuntime;
  job: InstallJob | null | undefined;
  onInstall: () => void;
}) {
  const what = `${RUNTIME_LABEL[runtime.kind]} ${runtime.install}`;
  if (installing(job)) {
    const percent =
      job!.state === "downloading" && job!.total ? Math.round((job!.downloaded / job!.total) * 100) : null;
    return (
      <span
        role="status"
        className="relative shrink-0 overflow-hidden rounded-md border px-2.5 py-1 font-mono text-[11px]"
      >
        <span
          className="absolute inset-0 origin-left bg-ember/15 transition-transform"
          style={{ transform: `scaleX(${(percent ?? 100) / 100})` }}
        />
        <span className="relative">
          {t("Installing {version}", { version: job!.version })}
          {percent !== null && ` · ${percent}%`}
        </span>
      </span>
    );
  }
  return (
    <span className="flex shrink-0 items-center gap-2">
      {job?.state === "failed" && (
        <span className="max-w-48 truncate text-[11.5px] text-destructive" title={job.error ?? undefined}>
          {job.error}
        </span>
      )}
      <Button size="xs" variant="outline" onClick={onInstall} title={t("Download {what}", { what })}>
        <Download data-icon="inline-start" /> {job?.state === "failed" ? t("Try again") : t("Install")}
      </Button>
    </span>
  );
}
