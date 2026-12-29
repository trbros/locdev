// Updates. The app's own come from the Tauri shell (signed latest.json);
// the daemon/CLI ones are read by the daemon from the published releases.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { toast } from "sonner";

import { backend, request } from "@/lib/daemon";
import type { AppUpdateProgress } from "@/lib/protocol";

import { errorMessage } from "./use-daemon";
import { t } from "@/lib/i18n";

/** Releases and how this daemon/CLI compares (cached by the daemon for 6 h). */
export function useReleases() {
  return useQuery({
    queryKey: ["updates", "releases"],
    queryFn: async () => {
      const { type: _, ...status } = await request({ type: "update_check" }, "updates");
      return status;
    },
    retry: false,
    staleTime: 60_000,
  });
}

export function useReleasesRefresh() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      const { type: _, ...status } = await request({ type: "update_check", refresh: true }, "updates");
      return status;
    },
    onSuccess: (status) => client.setQueryData(["updates", "releases"], status),
    onError: (error) => toast.error(t("Could not check for updates"), { description: errorMessage(error) }),
  });
}

/** What the app's updater offers: the latest release, or `tag` exactly. */
export function useAppUpdate(tag: string | null = null, enabled = true) {
  return useQuery({
    queryKey: ["updates", "app", tag],
    queryFn: () => backend.appUpdateCheck(tag),
    enabled,
    retry: false,
    staleTime: 5 * 60_000,
  });
}

/** Installs a version and restarts into it, with the progress on the way. */
export function useAppInstall() {
  const client = useQueryClient();
  const [progress, setProgress] = useState<AppUpdateProgress | null>(null);
  useEffect(() => {
    let off: (() => void) | undefined;
    let gone = false;
    backend.onAppUpdateProgress((p) => setProgress(p)).then((unlisten) => (gone ? unlisten() : (off = unlisten)));
    return () => {
      gone = true;
      off?.();
    };
  }, []);
  const install = useMutation({
    mutationFn: (tag: string | null) => backend.appUpdateInstall(tag, true),
    onMutate: () => setProgress(null),
    // A failed one started the daemon again.
    onError: () => client.invalidateQueries(),
  });
  return { install, progress };
}
