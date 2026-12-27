// Ports of programs LocDev doesn't run, served at a .test address. The
// daemon finds what is open; this only asks and shows.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { errorMessage } from "@/hooks/use-daemon";
import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import { openInBrowser } from "@/lib/system";
import type { ForwardRequest, ForwardStatus } from "@/lib/protocol";

const KEY = ["forwards"];

const status = async (req: ForwardRequest): Promise<ForwardStatus> => {
  const { type: _, ...rest } = await request(req, "forwards");
  return rest;
};

export function useForwards() {
  return useQuery({
    queryKey: KEY,
    queryFn: () => status({ type: "forward_list" }),
    refetchInterval: 5000,
    retry: false,
  });
}

export function useForwardSet() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ port, name }: { port: number; name: string }) => status({ type: "forward_set", port, name }),
    onSuccess: (next, { port, name }) => {
      client.setQueryData(KEY, next);
      const made = next.forwards.find((f) => f.port === port && f.name === name) ?? null;
      const url = made?.url;
      toast.success(t("Port {port} is at {domain}", { port, domain: made?.domain ?? `${name}.test` }), {
        action: url ? { label: t("Open"), onClick: () => openInBrowser(url) } : undefined,
      });
    },
    // Before it resolves: an answered question mustn't come back.
    onSettled: () => client.invalidateQueries({ queryKey: ["status"] }),
  });
}

/** Answers for servers that appeared and won't get an address. */
export function useForwardSkip() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async ({ ports, forever }: { ports: number[]; forever: boolean }) => {
      for (const port of ports) client.setQueryData(KEY, await status({ type: "forward_skip", port, forever }));
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["status"] }),
    onError: (error) => toast.error(t("Could not save the change"), { description: errorMessage(error) }),
  });
}

export function useForwardAsk() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (enabled: boolean) => status({ type: "forward_ask", enabled }),
    onSuccess: (next) => client.setQueryData(KEY, next),
    onError: (error) => toast.error(t("Could not save the change"), { description: errorMessage(error) }),
  });
}

export function useForwardRemove() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => status({ type: "forward_remove", name }),
    onSuccess: (next, name) => {
      client.setQueryData(KEY, next);
      toast(t("{domain} no longer goes to a port", { domain: `${name}.test` }));
    },
    onError: (error) => toast.error(t("Could not remove the address"), { description: errorMessage(error) }),
  });
}
