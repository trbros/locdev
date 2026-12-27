// File storage: LocDev's own server, the accounts at real services and each
// site's files. The daemon keeps the secrets and signs the links.

import { useInfiniteQuery, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { request } from "@/lib/daemon";
import { t, tn } from "@/lib/i18n";
import type { StorageConnection, StorageSettings } from "@/lib/protocol";

import { errorMessage } from "./use-daemon";

export function useStorage() {
  return useQuery({
    queryKey: ["storage", "status"],
    queryFn: async () => {
      const { type: _, ...status } = await request({ type: "storage_status" }, "storage_status");
      return status;
    },
    refetchInterval: 5000,
    retry: false,
  });
}

export function useStoredFiles(site: string, prefix: string, live: boolean) {
  return useInfiniteQuery({
    queryKey: ["storage", "files", site, prefix],
    queryFn: ({ pageParam }) =>
      request({ type: "storage_files", name: site, prefix, next: pageParam }, "storage_files"),
    initialPageParam: null as string | null,
    getNextPageParam: (page) => page.next,
    // What the site just uploaded shows up by itself; a real service bills each list.
    refetchInterval: live ? 3000 : false,
    retry: false,
  });
}

export function useStoredFile(site: string, key: string) {
  return useQuery({
    queryKey: ["storage", "file", site, key],
    queryFn: () => request({ type: "storage_read", name: site, key }, "storage_content"),
    staleTime: 60_000,
    retry: false,
  });
}

export function useStorageRequests(site: string, enabled: boolean) {
  return useQuery({
    queryKey: ["storage", "requests", site],
    queryFn: async () => (await request({ type: "storage_requests", name: site }, "storage_requests")).requests,
    refetchInterval: 3000,
    enabled,
    retry: false,
  });
}

export function useStorageSetup(site: string, enabled: boolean) {
  return useQuery({
    queryKey: ["storage", "setup", site],
    queryFn: async () => {
      const { type: _, ...plan } = await request({ type: "storage_setup", name: site }, "storage_setup");
      return plan;
    },
    enabled,
    retry: false,
  });
}

export function useStorageActions() {
  const client = useQueryClient();
  const refresh = () => client.invalidateQueries({ queryKey: ["storage"] });
  const failed = (title: string) => (e: Error) => {
    toast.error(title, { description: errorMessage(e) });
  };
  return {
    connect: useMutation({
      mutationFn: (v: { connection: StorageConnection; secret: string | null }) =>
        request({ type: "storage_connect", ...v }, "storage_status"),
      onSuccess: () => toast.success(t("Account saved"), { description: t("The secret key is in LocDev's vault.") }),
      onError: failed(t("Could not save the account")),
      onSettled: refresh,
    }),
    disconnect: useMutation({
      mutationFn: (id: string) => request({ type: "storage_disconnect", id }, "storage_status"),
      onError: failed(t("Could not remove the account")),
      onSettled: refresh,
    }),
    test: useMutation({
      mutationFn: (v: { id: string; bucket: string }) => request({ type: "storage_test", ...v }, "ok"),
      onSuccess: (_, v) => toast.success(t("The account opens {bucket}", { bucket: v.bucket })),
      onError: failed(t("The account doesn't open this bucket")),
    }),
    use: useMutation({
      mutationFn: (v: { name: string; settings: StorageSettings | null }) =>
        request({ type: "storage_use", ...v }, "storage_status"),
      onError: failed(t("Could not change the storage")),
      onSettled: refresh,
    }),
    upload: useMutation({
      mutationFn: async (v: { name: string; prefix: string; paths: string[] }) => {
        for (const path of v.paths) {
          const key = v.prefix + (path.split(/[\\/]/).pop() ?? path);
          await request({ type: "storage_upload", name: v.name, key, path }, "ok");
        }
      },
      onSuccess: (_, v) => toast.success(tn("Sent {n} file", "Sent {n} files", v.paths.length)),
      onError: failed(t("Could not send the file")),
      onSettled: refresh,
    }),
    remove: useMutation({
      mutationFn: (v: { name: string; keys: string[] }) => request({ type: "storage_delete", ...v }, "ok"),
      onError: failed(t("Could not delete the file")),
      onSettled: refresh,
    }),
    apply: useMutation({
      mutationFn: (v: { name: string; hash: string }) =>
        request({ type: "storage_setup_apply", ...v }, "storage_setup"),
      onError: failed(t("Not written")),
      onSettled: refresh,
    }),
  };
}

export async function storageLink(name: string, key: string, expires: number, download: boolean): Promise<string> {
  return (await request({ type: "storage_link", name, key, expires, download }, "storage_link")).url;
}
