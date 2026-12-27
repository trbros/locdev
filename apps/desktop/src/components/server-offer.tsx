// The question LocDev asks when a web server appears outside it (a Docker
// container, `npm run dev` in a terminal): give it a .test address? The
// daemon finds them and remembers the answers.

import { useEffect, useId, useState } from "react";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { errorMessage, useStatus } from "@/hooks/use-daemon";
import { useForwardSet, useForwardSkip } from "@/hooks/use-forward";
import { t } from "@/lib/i18n";
import type { OpenPort } from "@/lib/protocol";

export function ServerOffer() {
  const status = useStatus();
  const [asking, setAsking] = useState<OpenPort[]>([]);
  const offers = status.data?.offers;

  // Kept as they were when the question came up: the list mustn't change
  // under the user's hands. Never over another dialog.
  useEffect(() => {
    if (!offers?.length || asking.length) return;
    if (document.querySelector('[role="dialog"], [role="alertdialog"]')) return;
    setAsking(offers);
  }, [offers, asking.length]);

  if (!asking.length) return null;
  return <Question servers={asking} trusted={status.data?.tls.trusted ?? true} onClose={() => setAsking([])} />;
}

interface Answer {
  server: OpenPort;
  name: string;
  chosen: boolean;
  error?: string;
}

function Question({ servers, trusted, onClose }: { servers: OpenPort[]; trusted: boolean; onClose: () => void }) {
  const set = useForwardSet();
  const skip = useForwardSkip();
  const [answers, setAnswers] = useState<Answer[]>(() =>
    servers.map((server) => ({ server, name: server.suggested, chosen: true })),
  );
  const many = answers.length > 1;
  const chosen = answers.filter((a) => a.chosen);
  const busy = set.isPending || skip.isPending;

  const change = (port: number, to: Partial<Answer>) =>
    setAnswers((all) => all.map((a) => (a.server.port === port ? { ...a, ...to } : a)));

  const leave = async (forever: boolean) => {
    await skip.mutateAsync({ ports: answers.map((a) => a.server.port), forever }).catch(() => {});
    onClose();
  };

  const create = async () => {
    // The daemon points a name at the last port that asks for it: the same
    // name twice would lose the first address.
    const names = chosen.map((a) => a.name.trim().toLowerCase());
    const repeated = chosen.filter((_, i) => names.indexOf(names[i]) !== i);
    if (repeated.length) {
      for (const { server } of repeated) {
        change(server.port, { error: t("Another server above already has this name.") });
      }
      return;
    }
    let failed = false;
    for (const { server, name } of chosen) {
      try {
        await set.mutateAsync({ port: server.port, name: name.trim().toLowerCase() });
        // Done: a second try only has the ones that failed.
        setAnswers((all) => all.filter((a) => a.server.port !== server.port));
      } catch (error) {
        failed = true;
        change(server.port, { error: errorMessage(error) });
      }
    }
    if (failed) return;
    const left = answers.filter((a) => !a.chosen).map((a) => a.server.port);
    if (left.length) await skip.mutateAsync({ ports: left, forever: false }).catch(() => {});
    onClose();
  };

  return (
    <Dialog open onOpenChange={(open) => !open && !busy && void leave(false)}>
      <DialogContent className="sm:max-w-lg">
        <form
          className="contents"
          onSubmit={(e) => {
            e.preventDefault();
            void create();
          }}
        >
          <DialogHeader>
            <DialogTitle>
              {many
                ? t("{n} servers are running outside LocDev", { n: answers.length })
                : t("A server is running on port {port}", { port: answers[0]?.server.port ?? "" })}
            </DialogTitle>
            <DialogDescription>
              {many
                ? t(
                    "Want to open them at .test addresses with HTTPS? LocDev only points each address at a port: you keep starting and stopping them as you do today.",
                  )
                : t(
                    "Want to open it at a .test address with HTTPS? LocDev only points the address at the port: you keep starting and stopping it as you do today.",
                  )}
            </DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-4">
            {answers.map((answer) => (
              <Server key={answer.server.port} answer={answer} many={many} onChange={change} />
            ))}
          </ul>
          {!trusted && (
            <p className="text-[12.5px] text-muted-foreground">
              {t("The address opens with http until this computer trusts LocDev's certificate, in Settings → HTTPS.")}
            </p>
          )}
          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              className="sm:mr-auto"
              disabled={busy}
              onClick={() => void leave(true)}
            >
              {t("Never ask about this")}
            </Button>
            <Button type="button" variant="outline" disabled={busy} onClick={() => void leave(false)}>
              {t("Not now")}
            </Button>
            <Button
              type="submit"
              disabled={busy || chosen.length === 0 || chosen.some((a) => !a.name.trim())}
              className="bg-ember text-ember-foreground hover:bg-ember/85"
            >
              {t("Create address")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Server({
  answer: { server, name, chosen, error },
  many,
  onChange,
}: {
  answer: Answer;
  many: boolean;
  onChange: (port: number, to: Partial<Answer>) => void;
}) {
  const label = useId();
  return (
    <li className="flex flex-col gap-2">
      <div className="flex items-center gap-2.5 text-[13px]">
        {many && (
          <Checkbox
            checked={chosen}
            onCheckedChange={(on) => onChange(server.port, { chosen: on === true })}
            aria-labelledby={label}
          />
        )}
        <span id={label} className="font-medium">
          {server.container ?? server.suggested}
        </span>
        <span className="min-w-0 truncate font-mono text-[11.5px] text-muted-foreground">
          {server.container ? `Docker · ${server.image}` : server.process} · :{server.port}
        </span>
      </div>
      {chosen && (
        <span className="flex items-center gap-2 font-mono text-sm">
          <span className="text-muted-foreground">https://</span>
          <Input
            value={name}
            onChange={(e) => onChange(server.port, { name: e.target.value, error: undefined })}
            aria-label={t("Name for port {port}", { port: server.port })}
            aria-invalid={!!error}
            spellCheck={false}
            className="font-mono"
          />
          <span className="text-muted-foreground">.test</span>
        </span>
      )}
      {error && <p className="text-[12.5px] text-destructive">{error}</p>}
    </li>
  );
}
