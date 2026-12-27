import { ExternalLink, FileCode, FilePlus, Plus, Trash2, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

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
import { Input } from "@/components/ui/input";
import { errorMessage } from "@/hooks/use-daemon";
import { planTransport, useApplyTransport, useTransport } from "@/hooks/use-transport";
import { transportText } from "@/lib/daemon-text";
import { t, tn } from "@/lib/i18n";
import type { ProjectView, TransportPlan } from "@/lib/protocol";
import { openInBrowser } from "@/lib/system";
import { cn } from "@/lib/utils";

/** The app's own subdomains: a route per subdomain, with code that also runs in production. */
export function SubdomainTransport({ site }: { site: ProjectView }) {
  const query = useTransport(site.name);
  if (query.isPending) return null;
  return (
    <section aria-label={t("Subdomains answered by the app")} className="mt-5 rounded-lg border px-4 py-3">
      <div className="flex items-baseline gap-2">
        <h4 className="text-[13px] font-medium">{t("Subdomains answered by the app")}</h4>
        {query.data && <State plan={query.data} />}
      </div>
      {query.data ? (
        // The form starts again from what is in the project.
        <Body key={JSON.stringify(query.data.config)} site={site} plan={query.data} />
      ) : (
        <p className="mt-1 text-[12px] text-destructive">{errorMessage(query.error)}</p>
      )}
    </section>
  );
}

function State({ plan }: { plan: TransportPlan }) {
  if (plan.support === "native")
    return (
      <span className="font-mono text-[11px] text-phosphor">
        {t("built into {framework}", { framework: plan.framework })}
      </span>
    );
  if (plan.support === "unsupported" || plan.state === "none") return null;
  return (
    <span className={cn("font-mono text-[11px]", plan.state === "ready" ? "text-phosphor" : "text-amber")}>
      {plan.state === "ready" ? t("connected") : t("not finished")}
    </span>
  );
}

function Notes({ plan }: { plan: TransportPlan }) {
  return (
    <>
      {plan.steps.map((s) => (
        <div key={s.text} className="mt-2 text-[12px]">
          <p>
            {s.file && <code className="mr-1.5">{s.file}</code>}
            {transportText(s.text)}
          </p>
          {s.code && (
            <CodeView
              value={s.code}
              language={languageForPath(s.file ?? "x.js")}
              ariaLabel={s.file ?? t("Code to add")}
              className="mt-1 max-h-40"
            />
          )}
        </div>
      ))}
      {plan.warnings.map((w) => (
        <p key={w} className="mt-2 flex gap-2 text-[12px] text-muted-foreground">
          <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-amber" />
          {transportText(w)}
        </p>
      ))}
    </>
  );
}

function Body({ site, plan }: { site: ProjectView; plan: TransportPlan }) {
  const saved = Object.entries(plan.config.routes);
  const [rows, setRows] = useState(saved.length > 0 ? saved : Object.entries(plan.suggested));
  const [sub, setSub] = useState("");
  const [path, setPath] = useState("");
  const [domains, setDomains] = useState(plan.config.domains.join(", "));
  const [review, setReview] = useState<TransportPlan | null>(null);
  const [busy, setBusy] = useState(false);

  const fits = plan.support === "automatic" || (plan.support === "manual" && plan.steps.length > 0);
  if (!fits)
    return (
      <p className="mt-1 text-[12.5px] text-muted-foreground">
        {plan.note && transportText(plan.note)}{" "}
        {plan.docs && (
          <button
            type="button"
            className="inline-flex items-center gap-1 text-foreground underline underline-offset-2"
            onClick={() => void openInBrowser(plan.docs!)}
          >
            {t("Docs")} <ExternalLink className="size-3" />
          </button>
        )}
      </p>
    );

  const typed: [string, string][] = sub.trim() && path.trim() ? [[sub.trim().toLowerCase(), path.trim()]] : [];
  const all = [...rows.filter(([s]) => s !== typed[0]?.[0]), ...typed];
  const add = () => {
    setRows(all);
    setSub("");
    setPath("");
  };
  const open = async () => {
    setBusy(true);
    try {
      const next = await planTransport(site.name, {
        ...plan.config,
        routes: Object.fromEntries(all),
        domains: domains
          .split(/[\s,]+/)
          .map((d) => d.trim())
          .filter(Boolean),
      });
      if (next.files.length === 0) toast.success(t("Nothing to change: the project already has it"));
      else setReview(next);
    } catch (e) {
      toast.error(t("These rules can't be used"), { description: errorMessage(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <p className="mt-1 text-[12.5px] text-muted-foreground">
        {plan.support === "manual"
          ? plan.note && transportText(plan.note)
          : t(
              "{framework} only routes by path. LocDev adds a small file to the project that sends each subdomain to a path of the app, here and after a deploy.",
              { framework: plan.framework },
            )}
      </p>
      {rows.length > 0 && (
        <ul className="mt-2 divide-y rounded-lg border">
          {rows.map(([s, p]) => (
            <li key={s} className="flex items-center gap-3 px-3 py-1.5 font-mono text-[12.5px]">
              <span>
                {s}.{site.domain}
              </span>
              <span className="text-muted-foreground">→ {p}</span>
              <Button
                size="icon-sm"
                variant="ghost"
                className="ml-auto"
                aria-label={t("Remove {pattern}", { pattern: s })}
                onClick={() => setRows(rows.filter(([x]) => x !== s))}
              >
                <Trash2 />
              </Button>
            </li>
          ))}
        </ul>
      )}
      <form
        className="mt-2 flex flex-wrap items-center gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          aria-label={t("App subdomain")}
          value={sub}
          onChange={(e) => setSub(e.target.value)}
          placeholder={t("admin, or * for any")}
          className="h-7 w-44 font-mono text-[12px]"
        />
        <span className="font-mono text-[12px] text-muted-foreground">.{site.domain} →</span>
        <Input
          aria-label={t("Path in the app")}
          value={path}
          onChange={(e) => setPath(e.target.value)}
          placeholder={sub.includes("*") ? "/tenants/:subdomain" : "/admin"}
          className="h-7 w-48 font-mono text-[12px]"
        />
        <Button type="submit" size="xs" variant="outline" disabled={typed.length === 0}>
          <Plus data-icon="inline-start" /> {t("Add")}
        </Button>
      </form>
      <label className="mt-2 flex flex-wrap items-center gap-2 text-[12px]">
        {t("Production domain")}
        <Input
          value={domains}
          onChange={(e) => setDomains(e.target.value)}
          placeholder="shop.com"
          className="h-7 w-56 font-mono text-[12px]"
        />
      </label>
      <Notes plan={plan.state === "none" ? { ...plan, steps: [] } : plan} />
      <Button size="xs" className="mt-3" disabled={busy || all.length === 0} onClick={() => void open()}>
        {t("Review the files")}
      </Button>
      <Review site={site} plan={review} onClose={() => setReview(null)} />
    </>
  );
}

function Review({ site, plan, onClose }: { site: ProjectView; plan: TransportPlan | null; onClose: () => void }) {
  const apply = useApplyTransport(site.name);
  const library = plan?.files.filter((f) => f.library) ?? [];
  const own = plan?.files.filter((f) => !f.library) ?? [];
  return (
    <Dialog open={plan !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-h-[85vh] overflow-y-auto sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>{t("Files for the subdomains")}</DialogTitle>
          <DialogDescription>
            {t("They belong to the project: commit them, and production works without LocDev.")}
          </DialogDescription>
        </DialogHeader>
        {library.length > 0 && (
          <details className="text-[12px]">
            <summary className="cursor-pointer">
              {tn("{n} file of the subdomains package", "{n} files of the subdomains package", library.length)}
            </summary>
            <ul className="mt-1 font-mono text-muted-foreground">
              {library.map((f) => (
                <li key={f.path}>{f.path}</li>
              ))}
            </ul>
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
        {plan && <Notes plan={plan} />}
        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            {t("Close")}
          </Button>
          <Button
            disabled={apply.isPending}
            className="bg-ember text-ember-foreground hover:bg-ember/85"
            onClick={() =>
              plan &&
              apply.mutate(plan, {
                onSuccess: (done) => {
                  toast.success(t("Files written"), {
                    description:
                      done.state === "ready"
                        ? t("Restart the dev server if it doesn't notice them.")
                        : t("One edit is left; it's shown with the rules."),
                  });
                  onClose();
                },
                onError: (e) => toast.error(t("Not written"), { description: errorMessage(e) }),
              })
            }
          >
            {t("Write the files")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
