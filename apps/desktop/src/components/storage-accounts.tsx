import { ExternalLink, Pencil, Plus, Trash2 } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useStorageActions } from "@/hooks/use-storage";
import { storageText } from "@/lib/daemon-text";
import { t } from "@/lib/i18n";
import type { StorageConnection, StorageProvider, StorageStatus } from "@/lib/protocol";
import { openInBrowser } from "@/lib/system";

const EMPTY: StorageConnection = { id: "", provider: "aws", region: "", account: "", endpoint: "", access_key_id: "" };

/** Accounts at real services. Their secret keys go to the vault and never come back. */
export function StorageAccounts({ status }: { status: StorageStatus }) {
  const [editing, setEditing] = useState<StorageConnection | null>(null);
  const saved = editing !== null && status.connections.some((c) => c.id === editing.id && c.id !== "");
  return (
    <div className="flex max-w-3xl flex-col gap-4 px-8 py-5">
      <p className="text-[13px] text-muted-foreground">
        {t(
          "Sites use LocDev's own storage, with no account. Add one only to try a site against the real service: LocDev gives its keys to the site's processes and writes them to no file of the project.",
        )}
      </p>
      {status.connections.length > 0 && (
        <ul aria-label={t("Accounts")} className="divide-y rounded-lg border">
          {status.connections.map((c) => (
            <Account key={c.id} account={c} status={status} onEdit={() => setEditing(c)} />
          ))}
        </ul>
      )}
      {editing ? (
        <AccountForm
          key={editing.id}
          status={status}
          initial={editing}
          saved={saved}
          onClose={() => setEditing(null)}
        />
      ) : (
        <Button size="sm" variant="outline" className="self-start" onClick={() => setEditing(EMPTY)}>
          <Plus data-icon="inline-start" /> {t("Add an account")}
        </Button>
      )}
    </div>
  );
}

function Account({
  account,
  status,
  onEdit,
}: {
  account: StorageConnection;
  status: StorageStatus;
  onEdit: () => void;
}) {
  const actions = useStorageActions();
  const users = status.sites.filter((s) => s.settings?.connection === account.id);
  const [bucket, setBucket] = useState(users[0]?.settings?.bucket ?? "");
  return (
    <li className="flex flex-wrap items-center gap-3 px-3 py-2.5 text-[13px]">
      <div className="min-w-0 flex-1">
        <p>
          <span className="font-mono">{account.id}</span>{" "}
          <span className="text-muted-foreground">
            {status.providers.find((p) => p.provider === account.provider)?.label}
          </span>
        </p>
        <p className="truncate font-mono text-[11.5px] text-muted-foreground">
          {[account.access_key_id, account.region, account.account, account.endpoint].filter(Boolean).join(" · ")}
        </p>
        {users.length > 0 && (
          <p className="text-[12px] text-muted-foreground">
            {t("Used by {sites}", { sites: users.map((s) => s.name).join(", ") })}
          </p>
        )}
      </div>
      <form
        className="flex items-center gap-1.5"
        onSubmit={(e) => {
          e.preventDefault();
          actions.test.mutate({ id: account.id, bucket: bucket.trim() });
        }}
      >
        <Input
          aria-label={t("Bucket to test {account} with", { account: account.id })}
          value={bucket}
          onChange={(e) => setBucket(e.target.value)}
          placeholder={t("bucket")}
          className="h-7 w-36 font-mono text-[12px]"
        />
        <Button type="submit" size="xs" variant="outline" disabled={!bucket.trim() || actions.test.isPending}>
          {t("Test")}
        </Button>
      </form>
      <span className="flex">
        <Button size="icon-sm" variant="ghost" aria-label={t("Edit {name}", { name: account.id })} onClick={onEdit}>
          <Pencil />
        </Button>
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label={t("Remove {name}", { name: account.id })}
          onClick={() => {
            if (window.confirm(t("Remove {name} and its secret key from LocDev?", { name: account.id })))
              actions.disconnect.mutate(account.id);
          }}
        >
          <Trash2 />
        </Button>
      </span>
    </li>
  );
}

function AccountForm({
  status,
  initial,
  saved,
  onClose,
}: {
  status: StorageStatus;
  initial: StorageConnection;
  /** It exists: its name stays, and so does the secret unless another is typed. */
  saved: boolean;
  onClose: () => void;
}) {
  const actions = useStorageActions();
  const [form, setForm] = useState({ ...EMPTY, ...initial });
  const [secret, setSecret] = useState("");
  const info = status.providers.find((p) => p.provider === form.provider);
  const field = (key: "id" | "region" | "account" | "endpoint" | "access_key_id", label: string, hint: string) => (
    <label className="flex flex-col gap-1 text-[12px]">
      {label}
      <Input
        value={form[key]}
        onChange={(e) => setForm({ ...form, [key]: e.target.value })}
        placeholder={hint}
        disabled={key === "id" && saved}
        autoComplete="off"
        spellCheck={false}
        className="h-8 font-mono text-[12.5px]"
      />
    </label>
  );
  return (
    <form
      aria-label={t("Storage account")}
      className="flex flex-col gap-3 rounded-lg border px-4 py-3.5"
      onSubmit={(e) => {
        e.preventDefault();
        actions.connect.mutate({ connection: form, secret: secret || null }, { onSuccess: onClose });
      }}
    >
      <Select
        items={status.providers.map((p) => ({ value: p.provider, label: p.label }))}
        value={form.provider}
        onValueChange={(v) => setForm({ ...form, provider: v as StorageProvider })}
      >
        <SelectTrigger size="sm" aria-label={t("Service")} className="w-56">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {status.providers.map((p) => (
            <SelectItem key={p.provider} value={p.provider}>
              {p.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {info && (
        <p className="text-[12.5px] text-muted-foreground">
          {storageText(info.help)}{" "}
          <button
            type="button"
            className="inline-flex items-center gap-1 text-foreground underline underline-offset-2"
            onClick={() => void openInBrowser(info.docs)}
          >
            {t("Official guide")} <ExternalLink className="size-3" />
          </button>
        </p>
      )}
      <div className="grid gap-3 sm:grid-cols-2">
        {field("id", t("Name in LocDev"), "my-account")}
        {info?.needs_region && field("region", t("Region"), "us-east-1")}
        {info?.needs_account &&
          field("account", form.provider === "supabase" ? t("Project reference") : t("Account ID"), "")}
        {info?.needs_endpoint && field("endpoint", t("Endpoint"), "https://s3.example.com")}
        {field("access_key_id", t("Access key ID"), "")}
        <label className="flex flex-col gap-1 text-[12px]">
          {t("Secret access key")}
          <Input
            type="password"
            value={secret}
            onChange={(e) => setSecret(e.target.value)}
            placeholder={saved ? t("saved; type to replace it") : ""}
            autoComplete="off"
            className="h-8 font-mono text-[12.5px]"
          />
        </label>
      </div>
      <div className="flex gap-2">
        <Button type="submit" size="sm" disabled={actions.connect.isPending || !form.id || !form.access_key_id}>
          {t("Save the account")}
        </Button>
        <Button type="button" size="sm" variant="ghost" onClick={onClose}>
          {t("Cancel")}
        </Button>
      </div>
    </form>
  );
}
