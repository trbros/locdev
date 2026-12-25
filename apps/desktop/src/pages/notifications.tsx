import { Bell, BellOff, Check, CheckCheck, ChevronRight, ExternalLink, Send, X } from "lucide-react";
import { memo, useMemo, useState } from "react";

import { Page, Section, SubTabs, useCrumbs } from "@/components/page";
import { Led, type Tone } from "@/components/status";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { Switch } from "@/components/ui/switch";
import {
  useDaemonDown,
  useMarkNotifications,
  useNotifications,
  useSettings,
  useTestNotification,
} from "@/hooks/use-daemon";
import { useOpenNotification } from "@/hooks/use-open-notification";
import { uptime } from "@/lib/format";
import { NOTIFICATION_TABS, subById, viewById } from "@/lib/nav";
import { CATEGORY_LABEL, type Notification, type NotificationCategory } from "@/lib/protocol";
import { useUi } from "@/lib/ui-state";
import { cn } from "@/lib/utils";
import { t, tn } from "@/lib/i18n";

const TONE: Record<Notification["severity"], Tone> = { info: "info", warn: "warn", error: "fail" };

export function NotificationsView() {
  const view = viewById("notifications");
  const { sub: current, navigate } = useUi();
  const sub = subById(view, current)!;
  const crumbs = useCrumbs(view, sub);
  const down = useDaemonDown();
  const unread = useNotifications(false).data?.unread ?? 0;
  const mark = useMarkNotifications();

  return (
    <Page
      view={view}
      crumbs={crumbs}
      wide
      actions={
        sub.id === "pending" &&
        unread > 0 && (
          <Button variant="outline" size="sm" onClick={() => mark.mutate({ read: true })}>
            <CheckCheck data-icon="inline-start" /> {t("Mark all read")}
          </Button>
        )
      }
      tabs={
        <SubTabs
          items={NOTIFICATION_TABS.map((t) => ({
            ...t,
            badge:
              t.id === "pending" && unread > 0 ? (
                <span className="rounded-full bg-ember/15 px-1.5 font-mono text-[10px] text-ember">{unread}</span>
              ) : undefined,
          }))}
          value={sub.id}
          onChange={(id) => navigate("notifications", id)}
        />
      }
    >
      {down ? (
        <p className="text-sm text-muted-foreground">{t("Start the daemon to see notifications.")}</p>
      ) : sub.id === "preferences" ? (
        <Preferences />
      ) : (
        <List key={sub.id} history={sub.id === "history"} />
      )}
    </Page>
  );
}

/** How many of a type show at once: a page of hundreds would crawl. */
const PAGE = 8;

interface TypeGroup {
  category: NotificationCategory;
  items: Notification[];
}

interface SiteGroup {
  /** The site's name, or null for what belongs to no site. */
  site: string | null;
  items: Notification[];
  unread: number;
  worst: Notification["severity"];
  types: TypeGroup[];
}

const siteOf = (n: Notification) => n.project ?? n.link?.project ?? null;
const RANK: Record<Notification["severity"], number> = { info: 0, warn: 1, error: 2 };

/** By site (the one with the latest first), then by type. */
function group(items: Notification[]): SiteGroup[] {
  const groups = new Map<string | null, SiteGroup>();
  for (const n of [...items].sort((a, b) => b.created_at - a.created_at)) {
    const site = siteOf(n);
    let g = groups.get(site);
    if (!g) groups.set(site, (g = { site, items: [], unread: 0, worst: "info", types: [] }));
    g.items.push(n);
    if (!n.read) {
      g.unread++;
      if (RANK[n.severity] > RANK[g.worst]) g.worst = n.severity;
    }
    let type = g.types.find((x) => x.category === n.category);
    if (!type) g.types.push((type = { category: n.category, items: [] }));
    type.items.push(n);
  }
  return [...groups.values()];
}

function List({ history }: { history: boolean }) {
  const list = useNotifications(history);
  const [type, setType] = useState<NotificationCategory | null>(null);
  // Only what the user opened or closed; the first group starts open.
  const [toggled, setToggled] = useState<Record<string, boolean>>({});
  const items = useMemo(() => (list.data?.notifications ?? []).filter((n) => history || !n.read), [list.data, history]);
  const counts = useMemo(() => {
    const by = new Map<NotificationCategory, number>();
    for (const n of items) by.set(n.category, (by.get(n.category) ?? 0) + 1);
    return [...by].sort((a, b) => b[1] - a[1]);
  }, [items]);
  // The last one of a type was read: back to all of them.
  const filter = counts.some(([c]) => c === type) ? type : null;
  const groups = useMemo(() => group(filter ? items.filter((n) => n.category === filter) : items), [items, filter]);

  if (list.isPending) {
    return (
      <div className="flex flex-col gap-2">
        {[0, 1, 2].map((i) => (
          <Skeleton key={i} className="h-14" />
        ))}
      </div>
    );
  }
  if (!items.length) {
    return (
      <div className="dots flex flex-col items-center gap-2 rounded-xl border py-12 text-center">
        <Bell className="size-5 text-muted-foreground" />
        <p className="text-sm">{history ? t("No notifications yet.") : t("You're all caught up.")}</p>
        <p className="max-w-sm text-[13px] text-muted-foreground">
          {t(
            "LocDev notifies about dependency updates, security advisories, dev servers that fail and the result of things you start. They stay here, even after restarts, until you dismiss them.",
          )}
        </p>
      </div>
    );
  }

  return (
    <>
      {counts.length > 1 && (
        <div role="group" aria-label={t("Type")} className="flex flex-wrap gap-1.5">
          <TypeChip label={t("All")} count={items.length} active={!filter} onClick={() => setType(null)} />
          {counts.map(([category, count]) => (
            <TypeChip
              key={category}
              label={CATEGORY_LABEL[category]}
              count={count}
              active={filter === category}
              onClick={() => setType(filter === category ? null : category)}
            />
          ))}
        </div>
      )}
      <div className="flex flex-col gap-3">
        {groups.map((g, i) => {
          const key = g.site ?? "";
          const open = toggled[key] ?? i === 0;
          return (
            <SitePanel key={key} group={g} open={open} onToggle={() => setToggled({ ...toggled, [key]: !open })} />
          );
        })}
      </div>
    </>
  );
}

function TypeChip({
  label,
  count,
  active,
  onClick,
}: {
  label: string;
  count: number;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={cn(
        "flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-[12px] text-muted-foreground transition-colors hover:text-foreground",
        active && "border-ember/50 bg-ember/6 text-foreground",
      )}
    >
      {label} <span className="font-mono text-[11px]">{count}</span>
    </button>
  );
}

/** A site's notifications: a line with the counts, and the list when open. */
function SitePanel({ group: g, open, onToggle }: { group: SiteGroup; open: boolean; onToggle: () => void }) {
  const mark = useMarkNotifications();
  const { openSite } = useUi();
  const title = g.site ?? t("LocDev");
  const unread = g.items.filter((n) => !n.read).map((n) => n.id);
  const kept = g.items.filter((n) => !n.dismissed).map((n) => n.id);

  return (
    <section aria-label={title} className="rounded-lg border">
      <div className="flex items-center gap-2 pr-2">
        <h2 className="min-w-0 flex-1">
          <button
            type="button"
            aria-expanded={open}
            onClick={onToggle}
            className="flex w-full items-center gap-3 rounded-lg px-3.5 py-3 text-left"
          >
            <ChevronRight
              className={cn("size-3.5 shrink-0 text-muted-foreground transition-transform", open && "rotate-90")}
            />
            <Led tone={g.unread ? TONE[g.worst] : "off"} />
            <span className="truncate text-sm font-medium">{title}</span>
            <span className="shrink-0 font-mono text-[11.5px] text-muted-foreground">
              {tn("{n} notification", "{n} notifications", g.items.length)}
              {g.unread > 0 && g.unread < g.items.length && ` · ${t("{n} unread", { n: g.unread })}`}
            </span>
          </button>
        </h2>
        {g.site && (
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("Open {name}", { name: g.site })}
            title={t("Open {name}", { name: g.site })}
            onClick={() => openSite(g.site!)}
          >
            <ExternalLink />
          </Button>
        )}
        {unread.length > 0 && (
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("Mark all of {name} read", { name: title })}
            title={t("Mark all of {name} read", { name: title })}
            onClick={() => mark.mutate({ ids: unread, read: true })}
          >
            <CheckCheck />
          </Button>
        )}
        {kept.length > 0 && (
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("Dismiss all of {name}", { name: title })}
            title={t("Dismiss all of {name}", { name: title })}
            onClick={() => mark.mutate({ ids: kept, dismissed: true })}
          >
            <X />
          </Button>
        )}
      </div>
      {open && (
        <div className="flex flex-col gap-3 border-t px-4 pt-3 pb-1">
          {g.types.map((type) => (
            <TypeList key={type.category} type={type} />
          ))}
        </div>
      )}
    </section>
  );
}

function TypeList({ type }: { type: TypeGroup }) {
  const [shown, setShown] = useState(PAGE);
  const left = type.items.length - shown;
  return (
    <div>
      <h3 className="flex items-baseline gap-2 text-[12px] text-muted-foreground">
        {CATEGORY_LABEL[type.category]} <span className="font-mono text-[11px]">{type.items.length}</span>
      </h3>
      <ul className="flex flex-col">
        {type.items.slice(0, shown).map((n) => (
          <Row key={n.id} n={n} />
        ))}
      </ul>
      {left > 0 && (
        <Button variant="ghost" size="xs" className="mb-2" onClick={() => setShown(shown + PAGE * 4)}>
          {t("Show {n} more", { n: Math.min(left, PAGE * 4) })}
        </Button>
      )}
    </div>
  );
}

/** Off screen it isn't laid out, and it only renders again when it changes. */
const Row = memo(function Row({ n }: { n: Notification }) {
  const open = useOpenNotification();
  const mark = useMarkNotifications();
  return (
    <li
      className={cn(
        "group -ml-1.5 flex gap-3 border-b pl-1.5 border-dashed py-3 [contain-intrinsic-size:auto_64px] [content-visibility:auto] last:border-b-0",
        n.dismissed && "opacity-60",
      )}
    >
      <span className="mt-1.5">
        <Led tone={n.read ? "off" : TONE[n.severity]} />
      </span>
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-2">
          <span className={cn("text-sm", !n.read && "font-medium")}>{n.title}</span>
          <span className="shrink-0 font-mono text-[10.5px] text-muted-foreground">
            {uptime(n.created_at)} {t("ago")}
            {n.dismissed && t(" · dismissed")}
          </span>
        </div>
        {n.body && <p className="mt-0.5 text-[13px] whitespace-pre-line text-muted-foreground">{n.body}</p>}
      </div>
      <div className="flex shrink-0 items-start gap-1 opacity-60 transition-opacity group-hover:opacity-100">
        {n.link && (
          <Button variant="ghost" size="xs" onClick={() => open(n)}>
            <ExternalLink data-icon="inline-start" /> {t("Open")}
          </Button>
        )}
        {!n.read && (
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("Mark read")}
            onClick={() => mark.mutate({ ids: [n.id], read: true })}
          >
            <Check />
          </Button>
        )}
        {!n.dismissed && (
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("Dismiss")}
            onClick={() => mark.mutate({ ids: [n.id], dismissed: true })}
          >
            <X />
          </Button>
        )}
      </div>
    </li>
  );
});

function Preferences() {
  const { query, update } = useSettings();
  const test = useTestNotification();
  const settings = query.data;
  if (!settings) return <Skeleton className="h-40" />;
  const set = (patch: Partial<typeof settings.notifications>) =>
    update.mutate({ ...settings, notifications: { ...settings.notifications, ...patch } });

  return (
    <>
      <Section title={t("desktop notifications")}>
        <label className="flex items-start gap-3 py-1.5">
          <Switch
            checked={settings.notifications.native}
            onCheckedChange={(native) => set({ native })}
            className="mt-0.5 data-checked:bg-ember"
          />
          <span>
            <span className="block text-sm">{t("Also show them through the system")}</span>
            <span className="block text-[12.5px] text-muted-foreground">
              {t(
                "Delivered by the daemon whenever no LocDev window is in front: hidden in the tray, closed or behind other windows. While this window is in front you get toasts instead, never both. What comes in while the computer is off or locked shows when it's back (several at once become one summary).",
              )}
            </span>
          </span>
        </label>
        <div className="mt-2">
          <Button variant="outline" size="sm" disabled={test.isPending} onClick={() => test.mutate()}>
            <Send data-icon="inline-start" /> {t("Send a test notification")}
          </Button>
        </div>
      </Section>
      <Section title={t("categories")}>
        <ul>
          {(Object.keys(CATEGORY_LABEL) as NotificationCategory[]).map((category) => {
            const on = settings.notifications.categories[category] ?? true;
            return (
              <li key={category} className="flex items-center gap-3 border-b border-dashed py-2 last:border-b-0">
                {on ? (
                  <Bell className="size-3.5 text-muted-foreground" />
                ) : (
                  <BellOff className="size-3.5 text-muted-foreground" />
                )}
                <span className="flex-1 text-sm">{CATEGORY_LABEL[category]}</span>
                <Switch
                  checked={on}
                  onCheckedChange={(next) =>
                    set({ categories: { ...settings.notifications.categories, [category]: next } })
                  }
                  className="data-checked:bg-ember"
                  aria-label={CATEGORY_LABEL[category]}
                />
              </li>
            );
          })}
        </ul>
        <p className="mt-2 text-[12.5px] text-muted-foreground">
          {t(
            "A turned-off category creates no notifications at all. How often dependencies are checked is in Settings → Automations.",
          )}
        </p>
      </Section>
    </>
  );
}
