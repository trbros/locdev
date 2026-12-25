// Sites open to the local network. The daemon opens the ports and knows the
// addresses; this only asks and shows.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { errorMessage } from "@/hooks/use-daemon";
import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import type { LanStatus } from "@/lib/protocol";

const KEY = ["lan"];

const status = async (req: Parameters<typeof request>[0]): Promise<LanStatus> => {
  const { type: _, ...rest } = await request(req, "lan_shares");
  return rest;
};

/** `watching`: a dialog is waiting for the phone to show up. */
export function useLan(watching = false) {
  return useQuery({
    queryKey: KEY,
    queryFn: () => status({ type: "lan_list" }),
    refetchInterval: watching ? 1500 : 5000,
    retry: false,
  });
}

export function useLanStart() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (site: string) => status({ type: "lan_start", site }),
    onSuccess: (next) => client.setQueryData(KEY, next),
    onError: (error) => toast.error(t("Could not open the site to the network"), { description: errorMessage(error) }),
  });
}

export function useLanStop() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (site: string) => status({ type: "lan_stop", site }),
    onSuccess: (next, site) => {
      client.setQueryData(KEY, next);
      toast(t("{site} is closed to the network", { site }));
    },
    onError: (error) => toast.error(t("Could not stop sharing"), { description: errorMessage(error) }),
  });
}
