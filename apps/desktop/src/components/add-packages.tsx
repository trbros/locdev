import { BadgeCheck, Info, PackagePlus, Search, ShieldAlert, TriangleAlert } from "lucide-react";
import { useState } from "react";

import { JobProgress } from "@/components/job-progress";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { SwitchField } from "@/components/ui/switch-field";
import { errorMessage, useCheckDeps, useJob } from "@/hooks/use-daemon";
import { useInstallPackages, useInstallPlan, usePackageSearch } from "@/hooks/use-packages";
import { packageText } from "@/lib/daemon-text";
import { intlLocale, t, tn } from "@/lib/i18n";
import {
  type FoundPackage,
  jobFinished,
  type PackageCheck,
  type PackageChoice,
  type PackageSpec,
  type ProjectView,
  type Registry,
  REGISTRY_LABEL,
} from "@/lib/protocol";
import { openInBrowser } from "@/lib/system";
import { cn } from "@/lib/utils";

const compact = new Intl.NumberFormat(intlLocale, { notation: "compact" });

function downloads({ count, period }: NonNullable<FoundPackage["downloads"]>): string {
  const n = compact.format(count);
  return {
    week: t("{n} a week", { n }),
    month: t("{n} a month", { n }),
    quarter: t("{n} in 90 days", { n }),
    total: t("{n} in total", { n }),
  }[period];
}

/** `name` or `name@version`; an npm scope starts with @ too. */
function parse(text: string): PackageSpec {
  const at = text.lastIndexOf("@");
  return at > 0 ? { name: text.slice(0, at), version: text.slice(at + 1) || null } : { name: text };
}

/** Searches the site's official registries and installs what the user picks. */
export function AddPackages({ site }: { site: ProjectView }) {
  const [text, setText] = useState("");
  const [query, setQuery] = useState("");
  const [registry, setRegistry] = useState<Registry | null>(null);
  const [picked, setPicked] = useState<string[]>([]);
  const [installing, setInstalling] = useState<PackageSpec[] | null>(null);
  const found = usePackageSearch(site.name, registry, query);
  const registries = found.data?.registries ?? [];
  const current = registry ?? found.data?.registry ?? null;
  const exactOnly = current === "pypi" || current === "go";
  const toggle = (name: string) =>
    setPicked((list) => (list.includes(name) ? list.filter((n) => n !== name) : [...list, name]));

  // No file in the site says which packages it has.
  if (found.isError && !query && !registry) return null;

  return (
    <section aria-label={t("Install packages")} className="rounded-lg border px-4 py-3">
      <form
        className="flex flex-wrap items-center gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          const spec = parse(text.trim());
          setPicked([]);
          // A version isn't searched for: straight to what installing it does.
          if (spec.version && current) setInstalling([spec]);
          else setQuery(spec.name);
        }}
      >
        <h4 className="mr-1 text-[13px] font-medium">{t("Install packages")}</h4>
        <Input
          aria-label={t("Search for a package")}
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={exactOnly ? t("the package's exact name") : t("name, name@version or what it does")}
          className="h-7 w-72 font-mono text-[12px]"
        />
        {registries.length > 1 && (
          <div role="radiogroup" aria-label={t("Registry")} className="flex rounded-md border p-0.5 text-[12px]">
            {registries.map((r) => (
              <button
                key={r}
                type="button"
                role="radio"
                aria-checked={current === r}
                onClick={() => {
                  setRegistry(r);
                  setPicked([]);
                }}
                className={cn(
                  "rounded px-2 py-0.5 text-muted-foreground hover:text-foreground",
                  current === r && "bg-foreground/[0.07] text-foreground",
                )}
              >
                {REGISTRY_LABEL[r]}
              </button>
            ))}
          </div>
        )}
        <Button type="submit" size="xs" variant="outline" disabled={!text.trim()}>
          <Search data-icon="inline-start" /> {t("Search")}
        </Button>
        {picked.length > 0 && (
          <Button
            type="button"
            size="xs"
            className="ml-auto bg-ember text-ember-foreground hover:bg-ember/85"
            onClick={() => setInstalling(picked.map((name) => ({ name })))}
          >
            <PackagePlus data-icon="inline-start" /> {tn("Review {n} package", "Review {n} packages", picked.length)}
          </Button>
        )}
      </form>
      <p className="mt-1.5 text-[12px] text-muted-foreground">
        {current &&
          (exactOnly
            ? t("From {registry}, the official registry, which only finds a package by its exact name.", {
                registry: REGISTRY_LABEL[current],
              })
            : t("Straight from {registry}, the official registry. You review each package before anything runs.", {
                registry: REGISTRY_LABEL[current],
              }))}
      </p>
      {query &&
        (found.isPending ? (
          <Skeleton className="mt-2 h-20" />
        ) : found.isError ? (
          <p className="mt-2 text-[12.5px] text-destructive">{errorMessage(found.error)}</p>
        ) : found.data.hits.length === 0 ? (
          <p className="mt-2 text-[12.5px] text-muted-foreground">{t("Nothing named {query} there.", { query })}</p>
        ) : (
          <ul aria-label={t("Packages found")} className="mt-2 max-h-80 divide-y overflow-y-auto rounded-lg border">
            {found.data.hits.map((hit) => (
              <li key={hit.name} className="flex items-start gap-3 px-3 py-2">
                <Checkbox
                  className="mt-0.5"
                  checked={picked.includes(hit.name)}
                  disabled={hit.installed}
                  onCheckedChange={() => toggle(hit.name)}
                  aria-label={t("Select {name}", { name: hit.name })}
                />
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap items-baseline gap-x-2 font-mono text-[12.5px]">
                    <button
                      type="button"
                      onClick={() => void openInBrowser(hit.page)}
                      className="truncate hover:text-ember hover:underline"
                    >
                      {hit.name}
                    </button>
                    <span className="text-[11.5px] text-muted-foreground">{hit.version}</span>
                    {hit.installed && <span className="text-[11px] text-phosphor">{t("in the project")}</span>}
                    {hit.downloads && (
                      <span className="ml-auto text-[11px] text-muted-foreground">{downloads(hit.downloads)}</span>
                    )}
                  </p>
                  <p className="line-clamp-2 text-[12px] text-muted-foreground">{hit.description}</p>
                </div>
              </li>
            ))}
          </ul>
        ))}
      {current && (
        <InstallDialog
          site={site.name}
          registry={current}
          packages={installing}
          onClose={(done) => {
            setInstalling(null);
            if (done) setPicked([]);
          }}
        />
      )}
    </section>
  );
}

const SIGNAL = {
  good: { icon: BadgeCheck, tone: "text-phosphor" },
  info: { icon: Info, tone: "text-muted-foreground" },
  warning: { icon: TriangleAlert, tone: "text-amber" },
  blocked: { icon: ShieldAlert, tone: "text-destructive" },
};

function Reviewed({ pkg }: { pkg: PackageCheck }) {
  return (
    <div className="rounded-lg border px-3 py-2.5">
      <div className="flex flex-wrap items-baseline gap-2 font-mono text-[13px]">
        <span className="font-semibold">{pkg.name}</span>
        <span>{pkg.version}</span>
        {pkg.license && <span className="text-[11px] text-muted-foreground">{pkg.license}</span>}
        <span className="ml-auto flex gap-3 font-sans text-[12px]">
          {pkg.repository && (
            <button
              type="button"
              onClick={() => void openInBrowser(pkg.repository!)}
              className="text-ember hover:underline"
            >
              {t("repository")}
            </button>
          )}
          <button type="button" onClick={() => void openInBrowser(pkg.page)} className="text-ember hover:underline">
            {t("registry")}
          </button>
        </span>
      </div>
      {pkg.description && <p className="mt-0.5 text-[12.5px] text-muted-foreground">{pkg.description}</p>}
      <ul className="mt-1.5 flex flex-col gap-1 text-[12.5px]">
        {pkg.signals.map((s) => {
          const { icon: Icon, tone } = SIGNAL[s.level];
          return (
            <li key={s.text} className="flex gap-1.5">
              <Icon className={cn("mt-0.5 size-3.5 shrink-0", tone)} />
              {packageText(s.text)}
            </li>
          );
        })}
        {pkg.advisories.map((a) => (
          <li key={a.id} className="flex gap-1.5">
            <ShieldAlert className="mt-0.5 size-3.5 shrink-0 text-destructive" />
            <span>
              <button
                type="button"
                onClick={() => void openInBrowser(a.url)}
                className="font-mono text-destructive hover:underline"
              >
                {a.id}
              </button>{" "}
              {a.summary}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** What is known about each package and the exact commands; then the job. */
export function InstallDialog({
  site,
  registry,
  packages,
  onClose,
}: {
  site: string;
  registry: Registry;
  /** `null` keeps it closed. */
  packages: PackageSpec[] | null;
  onClose: (done: boolean) => void;
}) {
  const [dev, setDev] = useState(false);
  const [runScripts, setRunScripts] = useState(false);
  const [jobId, setJobId] = useState<number | null>(null);
  const choice: PackageChoice | null = packages && {
    name: site,
    registry,
    packages,
    dev,
    run_scripts: runScripts,
  };
  const plan = useInstallPlan(jobId === null ? choice : null);
  const install = useInstallPackages();
  const refresh = useCheckDeps();
  const job = useJob(jobId);
  const blocked = plan.data?.packages.some((p) => p.signals.some((s) => s.level === "blocked"));

  const close = () => {
    const done = !!job.data && jobFinished(job.data.status) && job.data.status === "completed";
    if (done && (registry === "npm" || registry === "packagist")) refresh.mutate(site);
    setJobId(null);
    onClose(done);
  };

  return (
    <Dialog open={packages !== null} onOpenChange={(next) => !next && close()}>
      <DialogContent className="sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("Install in {site}", { site })}</DialogTitle>
          <DialogDescription>
            {t(
              "What {registry} says about each package, and the exact commands. Being in the registry isn't a guarantee: check that it's the one you want.",
              { registry: REGISTRY_LABEL[registry] },
            )}
          </DialogDescription>
        </DialogHeader>
        {jobId !== null ? (
          <JobProgress job={job.data} onClose={close} />
        ) : (
          <>
            <div className="flex flex-wrap gap-x-6 gap-y-2 text-sm">
              <SwitchField
                className="flex items-center gap-2"
                checked={dev}
                onCheckedChange={setDev}
                switchClassName="data-checked:bg-ember"
              >
                {t("Only for development")}
              </SwitchField>
              <SwitchField
                className="flex items-center gap-2"
                checked={runScripts}
                onCheckedChange={setRunScripts}
                switchClassName="data-checked:bg-ember"
              >
                {t("Run install scripts")}
              </SwitchField>
            </div>
            <div className="flex max-h-[50vh] flex-col gap-3 overflow-y-auto">
              {plan.isPending ? (
                <Skeleton className="h-24" />
              ) : plan.isError ? (
                <p className="text-sm text-destructive">{errorMessage(plan.error)}</p>
              ) : (
                <>
                  {plan.data.packages.map((p) => (
                    <Reviewed key={p.name} pkg={p} />
                  ))}
                  {plan.data.warnings.map((w) => (
                    <p key={w} className="text-[13px] text-amber">
                      {packageText(w)}
                    </p>
                  ))}
                  <pre className="overflow-x-auto rounded-md bg-well px-3 py-2 font-mono text-[12px]" data-selectable>
                    {plan.data.commands.map((c) => `$ ${c.join(" ")}`).join("\n")}
                  </pre>
                  <p className="text-[12px] text-muted-foreground">
                    {t("Runs in the site's folder and changes {files}.", { files: plan.data.files.join(", ") })}
                  </p>
                </>
              )}
            </div>
            <div className="flex justify-end gap-2">
              <Button variant="outline" onClick={close}>
                {t("Cancel")}
              </Button>
              <Button
                disabled={!plan.data || blocked || install.isPending}
                className="bg-ember text-ember-foreground hover:bg-ember/85"
                onClick={() =>
                  choice &&
                  plan.data &&
                  install.mutate(
                    // The versions that were shown, not newer ones.
                    {
                      ...choice,
                      packages: plan.data.packages.map(({ name, version, exact }) => ({ name, version, exact })),
                    },
                    { onSuccess: (job) => setJobId(job.id) },
                  )
                }
              >
                {t("Install")}
              </Button>
            </div>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
