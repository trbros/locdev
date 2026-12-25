import { Download } from "lucide-react";
import { getLocale, getTranslations } from "next-intl/server";
import { DocsSearch } from "@/components/docs/docs-search";
import { type GuideTitles, MainMenu } from "@/components/navigation/main-menu";
import { MobileMenu } from "@/components/navigation/mobile-menu";
import {
	LocaleSwitcher,
	ThemeSwitch,
} from "@/components/navigation/site-controls";
import { GitHub } from "@/components/system-icons";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import { getDocLabels } from "@/lib/docs-labels";
import { docsMenuGuides } from "@/lib/navigation";
import { githubRepo } from "@/lib/repository";
import { Brand } from "../brand";

export async function SiteHeader() {
	const t = await getTranslations("Nav");
	const { titles } = getDocLabels(await getLocale());
	const guides = Object.fromEntries(
		docsMenuGuides.map((slug) => [slug, titles[slug]]),
	) as GuideTitles;
	return (
		<>
			<a className="skip-link" href="#main-content">
				{t("skip")}
			</a>
			<header className="site-header">
				<div className="page-container wide header-row">
					<Brand />
					<MainMenu guides={guides} version={appVersion} />
					<div className="header-tools">
						<DocsSearch />
						<span className="header-wide">
							<LocaleSwitcher />
						</span>
						<span className="header-wide">
							<ThemeSwitch />
						</span>
						<a
							href={githubRepo}
							target="_blank"
							rel="noopener noreferrer"
							className="icon-button header-wide"
							aria-label="GitHub"
						>
							<GitHub className="size-[18px]" aria-hidden="true" />
						</a>
						<Link href="/download" className="btn-ember small header-install">
							<Download size={16} aria-hidden="true" />
							{t("install")}
						</Link>
						<MobileMenu guides={guides} />
					</div>
				</div>
			</header>
		</>
	);
}
