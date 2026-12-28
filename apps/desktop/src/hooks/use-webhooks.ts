// Webhooks the sites received. The daemon signs what is sent again; no
// signing secret ever comes here, only the name of its variable.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { request } from "@/lib/daemon";
import { webhookError } from "@/lib/daemon-text";
import { t } from "@/lib/i18n";
import type { WebhookDetail, WebhookProvider, WebhookSettings } from "@/lib/protocol";

import { errorMessage } from "./use-daemon";

export function useWebhooks() {
  return useQuery({
    queryKey: ["webhooks", "status"],
    queryFn: async () => {
      const { type: _, ...status } = await request({ type: "webhook_status" }, "webhook_status");
      return status;
    },
    refetchInterval: 5000,
    retry: false,
  });
}

export function useWebhookList(site: string) {
  return useQuery({
    queryKey: ["webhooks", "list", site],
    queryFn: async () => (await request({ type: "webhook_list", site }, "webhooks")).webhooks,
    refetchInterval: 2000,
    retry: false,
  });
}

/** `version` changes with each delivery, so an open webhook follows its own. */
export function useWebhook(site: string, id: string, version: string) {
  return useQuery({
    queryKey: ["webhooks", "one", site, id, version],
    queryFn: () => request({ type: "webhook_get", site, id }, "webhook"),
    placeholderData: (previous) => (previous?.summary.id === id ? previous : undefined),
    retry: false,
  });
}

function answered(webhook: WebhookDetail) {
  const { status, error } = webhook.summary;
  if (status && status < 400) toast.success(t("The site answered {status}", { status }));
  else if (status) toast.error(t("The site answered {status}", { status }));
  else toast.error(t("The site didn't answer"), { description: error ? webhookError(error) : undefined });
}

export function useWebhookActions() {
  const client = useQueryClient();
  const refresh = () => client.invalidateQueries({ queryKey: ["webhooks"] });
  const failed = (title: string) => (e: Error) => {
    toast.error(title, { description: errorMessage(e) });
  };
  return {
    replay: useMutation({
      mutationFn: (v: { site: string; id: string; path?: string; body?: string; original?: boolean }) =>
        request({ type: "webhook_replay", ...v }, "webhook"),
      onSuccess: answered,
      onError: failed(t("Not sent")),
      onSettled: refresh,
    }),
    send: useMutation({
      mutationFn: (v: { site: string; provider: WebhookProvider; event: string; path: string; body: string }) =>
        request({ type: "webhook_send", ...v }, "webhook"),
      onSuccess: answered,
      onError: failed(t("Not sent")),
      onSettled: refresh,
    }),
    settings: useMutation({
      mutationFn: (v: { site: string; settings: WebhookSettings }) =>
        request({ type: "webhook_settings", ...v }, "webhook_status"),
      onError: failed(t("Not saved")),
      onSettled: refresh,
    }),
    clear: useMutation({
      mutationFn: (v: { site: string; id?: string }) => request({ type: "webhook_clear", ...v }, "webhooks"),
      onError: failed(t("Could not delete it")),
      onSettled: refresh,
    }),
  };
}
