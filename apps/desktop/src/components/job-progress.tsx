import { Led } from "@/components/status";
import { Button } from "@/components/ui/button";
import { t } from "@/lib/i18n";
import { type Job, jobFinished } from "@/lib/protocol";

/** A package job while it runs and what came out of it. */
export function JobProgress({ job, onClose }: { job: Job | undefined; onClose: () => void }) {
  const done = !!job && jobFinished(job.status);
  const tone = !done ? "info" : job.status === "completed" ? "live" : job.status === "failed" ? "fail" : "warn";
  return (
    <>
      <div className="flex items-center gap-2 font-mono text-[12.5px]">
        <Led tone={tone} live={!done} />
        {job?.status ?? t("queued")}
        {job?.progress && ` · ${job.progress.label}`}
      </div>
      <pre
        className="max-h-72 overflow-auto rounded-md bg-well px-3 py-2 font-mono text-[11.5px] leading-relaxed"
        data-selectable
      >
        {(job?.log ?? []).join("\n") || "waiting…"}
      </pre>
      {job?.result && <p className="text-sm text-phosphor">{job.result}</p>}
      {job?.error && <p className="text-sm text-destructive">{job.error}</p>}
      <div className="flex justify-end">
        <Button variant="outline" onClick={onClose}>
          {done ? t("Close") : t("Hide (it keeps running)")}
        </Button>
      </div>
    </>
  );
}
