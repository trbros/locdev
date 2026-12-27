import {
  ChevronRight,
  Copy,
  Download,
  ExternalLink,
  File,
  FileImage,
  Folder,
  FolderOpen,
  Globe,
  KeyRound,
  Link,
  RefreshCw,
  Trash2,
  Upload,
} from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";

import { SubTabs, useCrumbs, ViewHeading } from "@/components/page";
import { StorageAccounts } from "@/components/storage-accounts";
import { StorageSetup } from "@/components/storage-setup";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Skeleton } from "@/components/ui/skeleton";
import { errorMessage, useProjectAction } from "@/hooks/use-daemon";
import {
  storageLink,
  useStorage,
  useStorageActions,
  useStorageRequests,
  useStoredFile,
  useStoredFiles,
} from "@/hooks/use-storage";
import { intlLocale, t } from "@/lib/i18n";
import { type SubDef, subById, viewById } from "@/lib/nav";
import type { StorageSite, StorageStatus, StoredFile } from "@/lib/protocol";
import { copyText, openInBrowser, pickFiles } from "@/lib/system";
import { cn } from "@/lib/utils";

const TABS: SubDef[] = [
  { id: "files", label: t("Files"), description: t("What each site uploaded"), icon: FolderOpen },
  {
    id: "accounts",
    label: t("Accounts"),
    description: t("Amazon S3, Cloudflare R2 and other services"),
    icon: KeyRound,
  },
];

const OFF = "off";
const LOCAL = "local";

function size(bytes: number) {
  return bytes < 1024
    ? `${bytes} B`
    : bytes < 1048576
      ? `${(bytes / 1024).toFixed(1)} KB`
      : `${(bytes / 1048576).toFixed(1)} MB`;
}

const when = (ms: number) => new Date(ms).toLocaleString(intlLocale, { dateStyle: "short", timeStyle: "short" });

export function StorageView() {
  const view = viewById("tools");
  const crumbs = useCrumbs(view, subById(view, "storage")!);
  const storage = useStorage();
  const [tab, setTab] = useState("files");
  const [chosen, setChosen] = useState<string | null>(null);
  const status = storage.data;
  const sites = status?.sites ?? [];
  // Opens on a site that has files to show.
  const site = sites.find((s) => s.name === chosen) ?? sites.find((s) => s.settings) ?? sites[0];

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-col gap-3 px-8 pt-5">
        <ViewHeading
          view={view}
          title={t("Storage")}
          crumbs={crumbs}
          description={
            status?.port
              ? t("An S3-compatible server on 127.0.0.1:{port}, with real signed links. Files stay on this computer.", {
                  port: status.port,
                })
              : (status?.error ?? "starting…")
          }
        />
        <SubTabs items={TABS} value={tab} onChange={setTab} />
      </div>
      {storage.isPending ? (
        <Skeleton className="m-8 h-40" />
      ) : !status ? (
        <p className="p-8 text-sm text-destructive">{errorMessage(storage.error)}</p>
      ) : tab === "accounts" ? (
        <ScrollArea className="min-h-0 flex-1">
          <StorageAccounts status={status} />
        </ScrollArea>
      ) : !site ? (
        <p className="p-8 text-sm text-muted-foreground">{t("Add a site first: each one has its own files.")}</p>
      ) : (
        <div className="flex min-h-0 flex-1">
          <nav aria-label={t("Sites")} className="flex w-44 shrink-0 flex-col gap-0.5 overflow-y-auto border-r p-2">
            {sites.map((s) => (
              <button
                type="button"
                key={s.name}
                aria-current={s.name === site.name}
                onClick={() => setChosen(s.name)}
                className={cn(
                  "flex items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[13px] text-muted-foreground hover:bg-foreground/5 hover:text-foreground",
                  s.name === site.name && "bg-foreground/[0.07] text-foreground",
                )}
              >
                <Globe className="size-3.5 shrink-0" />
                <span className="truncate">{s.name}</span>
                {s.settings && (
                  <span
                    className="ml-auto size-1.5 shrink-0 rounded-full bg-phosphor"
                    role="img"
                    aria-label={t("on")}
                  />
                )}
              </button>
            ))}
          </nav>
          <SitePane key={site.name} site={site} status={status} onAccounts={() => setTab("accounts")} />
        </div>
      )}
    </div>
  );
}

function SitePane({ site, status, onAccounts }: { site: StorageSite; status: StorageStatus; onAccounts: () => void }) {
  const [setup, setSetup] = useState(false);
  const s = site.settings;
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <Where
        // The form starts again from what is saved.
        key={JSON.stringify(s)}
        site={site}
        status={status}
        onAccounts={onAccounts}
        onSetup={() => setSetup(true)}
      />
      {s ? (
        <Browser key={`${s.connection}/${s.bucket}`} site={site} />
      ) : (
        <p className="max-w-xl p-8 text-sm text-muted-foreground">
          {t(
            "Choose where this site's files go. With LocDev's storage, the site signs its uploads and links as it would with Amazon S3 or Cloudflare R2, and nothing leaves this computer.",
          )}
        </p>
      )}
      <StorageSetup site={site.name} open={setup} onClose={() => setSetup(false)} />
    </div>
  );
}

function Where({
  site,
  status,
  onAccounts,
  onSetup,
}: {
  site: StorageSite;
  status: StorageStatus;
  onAccounts: () => void;
  onSetup: () => void;
}) {
  const { use } = useStorageActions();
  const restart = useProjectAction();
  const s = site.settings;
  const saved = s ? (s.connection ?? LOCAL) : OFF;
  const [to, setTo] = useState(saved);
  const [bucket, setBucket] = useState(s?.bucket ?? site.default_bucket);
  const options = [
    { value: OFF, label: t("Off") },
    { value: LOCAL, label: t("LocDev, on this computer") },
    ...status.connections.map((c) => ({ value: c.id, label: c.id })),
  ];
  const changed = to !== saved || (to !== OFF && bucket !== s?.bucket);
  return (
    <div className="flex flex-col gap-2 border-b px-5 py-3 text-[12.5px]">
      <form
        className="flex flex-wrap items-center gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          use.mutate({
            name: site.name,
            settings: to === OFF ? null : { connection: to === LOCAL ? null : to, bucket: bucket.trim() },
          });
        }}
      >
        <Select items={options} value={to} onValueChange={(v) => setTo(String(v))}>
          <SelectTrigger size="sm" aria-label={t("Where files go")} className="h-7 w-56 text-[12.5px]">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((o) => (
              <SelectItem key={o.value} value={o.value}>
                {o.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        {to !== OFF && (
          <Input
            aria-label={t("Bucket")}
            value={bucket}
            onChange={(e) => setBucket(e.target.value)}
            className="h-7 w-44 font-mono text-[12px]"
          />
        )}
        <Button type="submit" size="xs" disabled={!changed || use.isPending}>
          {t("Save")}
        </Button>
        {status.connections.length === 0 && (
          <Button type="button" size="xs" variant="ghost" onClick={onAccounts}>
            {t("Use a real service…")}
          </Button>
        )}
        {s && (
          <Button type="button" size="xs" variant="outline" className="ml-auto" onClick={onSetup}>
            {t("Upload code…")}
          </Button>
        )}
      </form>
      {site.error && <p className="text-destructive">{site.error}</p>}
      {site.restart_needed && (
        <p className="flex items-center gap-2 text-amber">
          {t("The site is running with other settings.")}
          <Button
            size="xs"
            variant="outline"
            onClick={() => restart.mutate({ action: "restart_project", name: site.name })}
          >
            <RefreshCw data-icon="inline-start" /> {t("Restart it")}
          </Button>
        </p>
      )}
      {s && (
        <details>
          <summary className="cursor-pointer text-muted-foreground">{t("Variables the site gets")}</summary>
          <ul className="mt-1 font-mono text-[11.5px]" data-selectable>
            {site.env.map((v) => (
              <li key={v.key} className="truncate">
                {v.key}={v.value ?? <span className="text-muted-foreground">{t("in the vault")}</span>}
              </li>
            ))}
          </ul>
          {site.replaces.length > 0 && (
            <p className="mt-1 text-[12px] text-muted-foreground">
              {t("While it's on, these win over the project's .env: {keys}", { keys: site.replaces.join(", ") })}
            </p>
          )}
        </details>
      )}
    </div>
  );
}

function Browser({ site }: { site: StorageSite }) {
  const local = !site.settings?.connection;
  const [prefix, setPrefix] = useState("");
  const [selected, setSelected] = useState<string | null>(null);
  const list = useStoredFiles(site.name, prefix, local);
  const actions = useStorageActions();
  const folders = list.data?.pages.flatMap((p) => p.folders) ?? [];
  const files = list.data?.pages.flatMap((p) => p.files) ?? [];
  const current = files.find((f) => f.key === selected);
  const parts = prefix.split("/").filter(Boolean);
  const open = (next: string) => {
    setPrefix(next);
    setSelected(null);
  };
  const upload = async () => {
    const paths = await pickFiles();
    if (paths.length === 0) return;
    const names = paths.map((p) => p.split(/[\\/]/).pop());
    const there = files.map((f) => f.key.slice(prefix.length)).filter((name) => names.includes(name));
    if (there.length > 0 && !window.confirm(t("Replace {files}?", { files: there.join(", ") }))) return;
    actions.upload.mutate({ name: site.name, prefix, paths });
  };

  return (
    <div className="flex min-h-0 flex-1">
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex items-center gap-1 px-5 py-2 font-mono text-[12px]">
          <button type="button" className="hover:text-ember" onClick={() => open("")}>
            {site.settings?.bucket}
          </button>
          {parts.map((part, i) => (
            <span key={parts.slice(0, i + 1).join("/")} className="flex items-center gap-1">
              <ChevronRight className="size-3 text-muted-foreground" />
              <button
                type="button"
                className="hover:text-ember"
                onClick={() => open(`${parts.slice(0, i + 1).join("/")}/`)}
              >
                {part}
              </button>
            </span>
          ))}
          <Button
            size="xs"
            variant="outline"
            className="ml-auto font-sans"
            disabled={actions.upload.isPending}
            onClick={() => void upload()}
          >
            <Upload data-icon="inline-start" /> {t("Send files")}
          </Button>
        </div>
        {/* biome-ignore lint/a11y/noNoninteractiveTabindex: a scrollable region must take focus to scroll by keyboard */}
        <div className="min-h-0 flex-1 overflow-y-auto border-t" tabIndex={0} role="region" aria-label={t("Files")}>
          {list.isPending ? (
            <Skeleton className="m-5 h-24" />
          ) : list.isError ? (
            <p className="p-5 text-[12.5px] text-destructive">{errorMessage(list.error)}</p>
          ) : folders.length + files.length === 0 ? (
            <p className="p-5 text-[12.5px] text-muted-foreground">
              {t("No files yet. What the site uploads shows up here.")}
            </p>
          ) : (
            <ul className="divide-y">
              {folders.map((f) => (
                <li key={f}>
                  <button
                    type="button"
                    onClick={() => open(f)}
                    className="flex w-full items-center gap-2 px-5 py-1.5 text-left font-mono text-[12.5px] hover:bg-foreground/[0.03]"
                  >
                    <Folder className="size-3.5 text-ember" /> {f.slice(prefix.length)}
                  </button>
                </li>
              ))}
              {files.map((f) => {
                const Icon = /\.(png|jpe?g|gif|webp|avif|svg|ico)$/i.test(f.key) ? FileImage : File;
                return (
                  <li key={f.key}>
                    <button
                      type="button"
                      aria-pressed={f.key === selected}
                      onClick={() => setSelected(f.key)}
                      className={cn(
                        "flex w-full items-center gap-2 px-5 py-1.5 text-left font-mono text-[12.5px] hover:bg-foreground/[0.03]",
                        f.key === selected && "bg-foreground/[0.06]",
                      )}
                    >
                      <Icon className="size-3.5 shrink-0 text-muted-foreground" />
                      <span className="truncate">{f.key.slice(prefix.length)}</span>
                      <span className="ml-auto shrink-0 text-[11px] text-muted-foreground">{size(f.size)}</span>
                      <span className="w-32 shrink-0 text-right text-[11px] text-muted-foreground">
                        {when(f.modified)}
                      </span>
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
          {list.hasNextPage && (
            <Button size="xs" variant="ghost" className="m-3" onClick={() => void list.fetchNextPage()}>
              {t("Show more")}
            </Button>
          )}
        </div>
        {local && <Requests site={site.name} />}
      </div>
      {current && (
        <FilePane
          key={current.key}
          site={site.name}
          file={current}
          onDelete={() => {
            if (!window.confirm(t("Delete {name}?", { name: current.key }))) return;
            actions.remove.mutate({ name: site.name, keys: [current.key] }, { onSuccess: () => setSelected(null) });
          }}
        />
      )}
    </div>
  );
}

/** What the server answered to the site: why an upload failed. */
function Requests({ site }: { site: string }) {
  const [open, setOpen] = useState(false);
  const { data = [] } = useStorageRequests(site, open);
  return (
    <details className="border-t text-[12px]" onToggle={(e) => setOpen(e.currentTarget.open)}>
      <summary className="cursor-pointer px-5 py-2 text-muted-foreground">{t("Recent requests")}</summary>
      {open && (
        <ul aria-label={t("Recent requests")} className="max-h-44 overflow-y-auto pb-2 font-mono text-[11.5px]">
          {data.length === 0 && (
            <li className="px-5 font-sans text-muted-foreground">{t("The site hasn't used its storage yet.")}</li>
          )}
          {data.map((r) => (
            <li key={`${r.at}${r.method}${r.key}${r.status}`} className="px-5 py-0.5">
              <span className={r.status < 400 ? "text-phosphor" : "text-destructive"}>{r.status}</span> {r.method}{" "}
              {r.key || r.bucket}
              {r.signed_url && <span className="text-muted-foreground"> · {t("signed link")}</span>}
              {r.error && <p className="pl-8 font-sans text-muted-foreground">{r.error}</p>}
            </li>
          ))}
        </ul>
      )}
    </details>
  );
}

const TIMES = [
  { value: "60", label: t("1 minute") },
  { value: "3600", label: t("1 hour") },
  { value: "86400", label: t("1 day") },
  { value: "604800", label: t("7 days") },
];

function FilePane({ site, file, onDelete }: { site: string; file: StoredFile; onDelete: () => void }) {
  const [expires, setExpires] = useState("3600");
  const link = async (then: (url: string) => unknown, download = false) => {
    try {
      await then(await storageLink(site, file.key, Number(expires), download));
    } catch (e) {
      toast.error(t("Could not sign the link"), { description: errorMessage(e) });
    }
  };
  return (
    <aside aria-label={t("File")} className="flex w-80 shrink-0 flex-col gap-3 overflow-y-auto border-l p-4">
      <Preview site={site} file={file} />
      <p className="font-mono text-[12px] break-all" data-selectable>
        {file.key}
      </p>
      <p className="text-[12px] text-muted-foreground">
        {[file.content_type, size(file.size), when(file.modified)].filter(Boolean).join(" · ")}
      </p>
      <div className="flex flex-col gap-2 rounded-lg border p-3">
        <div className="flex items-center gap-2 text-[12.5px]">
          <Link className="size-3.5 text-muted-foreground" /> {t("Signed link")}
          <Select items={TIMES} value={expires} onValueChange={(v) => setExpires(String(v))}>
            <SelectTrigger size="sm" aria-label={t("The link lasts")} className="ml-auto h-7 text-[12px]">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {TIMES.map((o) => (
                <SelectItem key={o.value} value={o.value}>
                  {o.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <div className="flex gap-1.5">
          <Button size="xs" variant="outline" onClick={() => void link((url) => copyText(url, t("Link copied")))}>
            <Copy data-icon="inline-start" /> {t("Copy")}
          </Button>
          <Button size="xs" variant="outline" onClick={() => void link(openInBrowser)}>
            <ExternalLink data-icon="inline-start" /> {t("Open")}
          </Button>
          <Button size="xs" variant="outline" onClick={() => void link(openInBrowser, true)}>
            <Download data-icon="inline-start" /> {t("Download")}
          </Button>
        </div>
      </div>
      <Button size="xs" variant="ghost" className="self-start text-destructive" onClick={onDelete}>
        <Trash2 data-icon="inline-start" /> {t("Delete the file")}
      </Button>
    </aside>
  );
}

/** Images as images, text as text; nothing in a file runs. */
function Preview({ site, file }: { site: string; file: StoredFile }) {
  const content = useStoredFile(site, file.key);
  if (content.isPending) return <Skeleton className="h-40 shrink-0" />;
  if (content.isError) return <p className="text-[12px] text-destructive">{errorMessage(content.error)}</p>;
  const { content_type, base64, truncated } = content.data;
  const type = content_type.split(";")[0].trim();
  if (type.startsWith("image/") && !truncated)
    return (
      <img
        src={`data:${type};base64,${base64}`}
        alt={file.key}
        className="max-h-60 shrink-0 self-center rounded-md border bg-well object-contain"
      />
    );
  if (/^text\/|json|xml|javascript/.test(type)) {
    const bytes = Uint8Array.from(atob(base64.slice(0, 16_384)), (c) => c.charCodeAt(0));
    return (
      <pre className="max-h-60 shrink-0 overflow-auto rounded-md bg-well p-3 font-mono text-[11.5px]" data-selectable>
        {new TextDecoder().decode(bytes)}
      </pre>
    );
  }
  return (
    <p className="rounded-md border p-4 text-center text-[12px] text-muted-foreground">
      {truncated ? t("Too large to preview; open its link.") : t("No preview for {type}.", { type })}
    </p>
  );
}
