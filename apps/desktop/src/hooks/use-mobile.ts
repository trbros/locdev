// LocDev's app on the phone: the daemon listens, pairs and keeps the devices;
// this only asks and shows.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { errorMessage } from "@/hooks/use-daemon";
import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import type { MobileRequest, MobileStatus } from "@/lib/protocol";

const KEY = ["mobile"];

const ask = async (req: MobileRequest): Promise<MobileStatus> => {
  const { type: _, ...rest } = await request(req, "mobile");
  return rest;
};

export function useMobile() {
  return useQuery({
    queryKey: KEY,
    queryFn: () => ask({ type: "mobile_status" }),
    // A code on the screen: the phone may be using it right now.
    refetchInterval: (query) => (query.state.data?.pairing ? 1000 : 4000),
    retry: false,
  });
}

export function useMobileAsk() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ask,
    onSuccess: (next) => client.setQueryData(KEY, next),
    onError: (error) =>
      toast.error(t("Could not change the access from the phone"), { description: errorMessage(error) }),
  });
}
