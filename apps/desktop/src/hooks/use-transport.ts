// Subdomain transport: the daemon plans the files, the app shows them, and
// only the plan that was shown is written.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { request } from "@/lib/daemon";
import type { TransportConfig, TransportPlan } from "@/lib/protocol";

export async function planTransport(name: string, config?: TransportConfig): Promise<TransportPlan> {
  const { type: _, ...plan } = await request({ type: "subdomain_transport", name, config }, "subdomain_transport");
  return plan;
}

export function useTransport(name: string) {
  return useQuery({ queryKey: ["transport", name], queryFn: () => planTransport(name), retry: false });
}

export function useApplyTransport(name: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (plan: TransportPlan) => {
      const { type: _, ...done } = await request(
        { type: "subdomain_transport_apply", name, config: plan.config, hash: plan.hash },
        "subdomain_transport",
      );
      return done;
    },
    onSuccess: (done) => client.setQueryData(["transport", name], done),
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["transport", name] });
      void client.invalidateQueries({ queryKey: ["deploy", name] });
    },
  });
}
