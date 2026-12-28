// `locdev.toml` of a site: what it asks for, and setting the site up with it.
// Its commands come from the repository, so they are shown before they run.

import { FileCog, Play } from "lucide-react";
import { useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { toast } from "sonner";

import { Section } from "@/components/page";
import { PtyTerminal } from "@/components/pty-terminal";
import { Led } from "@/components/status";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/hooks/use-daemon";
import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import { type ProjectView, SERVICE_LABEL, type TerminalInfo } from "@/lib/protocol";

const STATE = {
  running: () => t("running"),
  stopped: () => t("will be started"),
  installed: () => t("will be created"),
  missing: () => t("install it first, in Services"),
};

export function ProjectFileSection({ site }: { site: ProjectView }) {
  const [terminal, setTerminal] = useState<TerminalInfo | null>(null);
  const view = useQuery({
    queryKey: ["project-file", site.name, terminal?.running],
    queryFn: () => request({ type: "project_file", name: site.name }, "project_file"),
    retry: false,
  });
  const setup = useMutation({
    mutationFn: () => request({ type: "setup_project", name: site.name }, "terminal"),
    onSuccess: setTerminal,
    onError: (e) => toast.error(t("The site wasn't set up"), { description: errorMessage(e) }),
  });
  const save = useMutation({
    mutationFn: () => request({ type: "save_project_file", name: site.name }, "project_file"),
    onSuccess: () => {
      toast.success(t("locdev.toml written in the site's folder"));
      void view.refetch();
    },
    onError: (e) => toast.error(t("locdev.toml wasn't written"), { description: errorMessage(e) }),
  });
  if (!view.data) return null;
  const { file, error, services, creates_env } = view.data;

  if (error) {
    return (
      <Section title="locdev.toml">
        <p className="text-[12.5px] text-destructive">{error}</p>
      </Section>
    );
  }
  if (!file) {
    return (
      <Button
        size="xs"
        variant="ghost"
        className="self-start text-muted-foreground"
        disabled={save.isPending}
        onClick={() => save.mutate()}
        title={t("Commit it, and a teammate runs this project with `locdev setup`")}
      >
        <FileCog data-icon="inline-start" /> {t("Write a locdev.toml from this site")}
      </Button>
    );
  }
  const processes = Object.entries(file.processes ?? {});

  return (
    <Section
      title="locdev.toml"
      aside={
        <Button
          size="xs"
          variant="outline"
          disabled={setup.isPending || terminal?.running}
          onClick={() => setup.mutate()}
        >
          <Play data-icon="inline-start" /> {t("Set up")}
        </Button>
      }
    >
      <p className="pb-2 text-[12.5px] text-muted-foreground">
        {t("What this project asks for. Set up runs the commands below on your computer.")}
      </p>
      <ul className="flex flex-col font-mono text-[12px]" data-selectable>
        {services.map((s) => (
          <li key={s.kind} className="flex items-center gap-2.5 py-1">
            <Led tone={s.state === "running" ? "live" : s.state === "missing" ? "fail" : "warn"} />
            {SERVICE_LABEL[s.kind]} {s.version === "*" ? "" : s.version}
            <span className="text-muted-foreground">{STATE[s.state]()}</span>
          </li>
        ))}
        {creates_env && <li className="py-1">{file.env} → .env</li>}
        {processes.map(([id, command]) => (
          <li key={id} className="py-1">
            <span className="text-muted-foreground">{id}:</span> {command}
          </li>
        ))}
        {(file.setup ?? []).map((command) => (
          <li key={command} className="py-1">
            <span className="text-muted-foreground">$</span> {command}
          </li>
        ))}
      </ul>
      {terminal && <PtyTerminal id={terminal.id} onInfo={setTerminal} className="mt-2 h-72" />}
    </Section>
  );
}
