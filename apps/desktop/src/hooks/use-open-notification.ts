import { useMarkNotifications } from "@/hooks/use-daemon";
import type { SiteTab, ViewId } from "@/lib/nav";
import type { Notification } from "@/lib/protocol";
import { useUi } from "@/lib/ui-state";

/** Opens what a notification is about. */
export function useOpenNotification() {
  const { navigate, openSite } = useUi();
  const mark = useMarkNotifications();
  return (n: Notification) => {
    if (!n.read) mark.mutate({ ids: [n.id], read: true });
    if (!n.link) return;
    if (n.link.view === "sites" && n.link.project) openSite(n.link.project, (n.link.sub ?? "overview") as SiteTab);
    else navigate(n.link.view as ViewId, n.link.sub ?? undefined);
  };
}
