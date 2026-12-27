// Finding and installing new packages. The daemon asks the official
// registries and runs the site's own package manager.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { request } from "@/lib/daemon";
import { t } from "@/lib/i18n";
import type { PackageChoice, Registry } from "@/lib/protocol";

import { errorMessage } from "./use-daemon";

/** With an empty `query`, only which registries the site uses. */
export function usePackageSearch(site: string, registry: Registry | null, query: string) {
  return useQuery({
    queryKey: ["packages", site, registry, query],
    queryFn: () => request({ type: "package_search", name: site, registry, query }, "package_search"),
    staleTime: 60_000,
    retry: false,
  });
}

export function useInstallPlan(choice: PackageChoice | null) {
  return useQuery({
    queryKey: ["packages-plan", choice],
    queryFn: async () => {
      const { type: _, ...plan } = await request({ type: "package_plan", ...choice! }, "package_plan");
      return plan;
    },
    enabled: choice !== null && choice.packages.length > 0,
    staleTime: 0,
    retry: false,
  });
}

export function useInstallPackages() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (choice: PackageChoice) => (await request({ type: "package_install", ...choice }, "job")).job,
    onError: (e) => toast.error(t("Could not start the install"), { description: errorMessage(e) }),
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: ["packages"] });
    },
  });
}
