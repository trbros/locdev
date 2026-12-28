// "Sign in with…" on a .test site: the return address providers accept, and
// LocDev's own test provider. The daemon's proxy answers both (`login.rs`).

import { Copy } from "lucide-react";
import { useState } from "react";

import { Section } from "@/components/page";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useStatus } from "@/hooks/use-daemon";
import { t } from "@/lib/i18n";
import type { ProjectView } from "@/lib/protocol";
import { copyText } from "@/lib/system";

function Address({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center gap-3 py-1 text-[12.5px]">
      <span className="w-32 shrink-0 text-muted-foreground">{label}</span>
      <code className="min-w-0 font-mono text-[12px] break-all" data-selectable>
        {value}
      </code>
      <Button
        size="icon-xs"
        variant="ghost"
        aria-label={`${t("Copy address")}: ${label}`}
        onClick={() => copyText(value)}
      >
        <Copy />
      </Button>
    </div>
  );
}

export function SocialLoginSection({ site }: { site: ProjectView }) {
  const [path, setPath] = useState("/auth/google/callback");
  const port = useStatus().data?.proxy.port;
  if (!port) return null;
  const base = `http://localhost${port === 80 ? "" : `:${port}`}/_locdev`;

  return (
    <Section title={t("social login")}>
      <p className="pb-3 text-[12.5px] text-muted-foreground">
        {t(
          "Google and others refuse .test return addresses but accept http://localhost. Register the address below and use it as your app's redirect URI: LocDev sends the browser on to {domain}.",
          { domain: site.domain },
        )}
      </p>
      <label className="flex items-center gap-3 pb-2 text-[12.5px]">
        <span className="w-32 shrink-0 text-muted-foreground">{t("Path in your app")}</span>
        <Input
          value={path}
          onChange={(e) => setPath(e.target.value)}
          spellCheck={false}
          className="h-8 max-w-80 font-mono text-[12px]"
        />
      </label>
      <Address label={t("Return address")} value={`${base}/callback/${site.name}/${path.trim().replace(/^\/+/, "")}`} />
      <Address label={t("Test provider")} value={`${base}/login`} />
      <p className="pt-2 text-[12px] text-muted-foreground">
        {t(
          "The test provider is an OpenID Connect issuer with made-up people: any client id and secret work, with no account and no internet.",
        )}
      </p>
    </Section>
  );
}
