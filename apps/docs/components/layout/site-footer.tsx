import { ArrowUp } from "lucide-react";
import { getTranslations } from "next-intl/server";
import { CookiePreferencesButton } from "@/components/cookie-consent/cookie-consent";
import { Link } from "@/i18n/navigation";
import { appVersion } from "@/lib/app-version";
import { githubRepo, repository } from "@/lib/repository";
import { route } from "@/lib/routes.generated";
import { siteInformation } from "@/lib/site-information";
import { Brand } from "../brand";
import { GitHub, Instagram } from "../system-icons";
import { TrioooLogo } from "../triooo-logo";

export async function SiteFooter() {
	const [t, nav] = await Promise.all([
		getTranslations("Footer"),
		getTranslations("Nav"),
	]);
	const external = {
		target: "_blank",
		rel: "noopener noreferrer",
	} as const;
	const columns = [
		{
			id: "product",
			links: [
				["/features", nav("features")],
				["/stacks", nav("stacks")],
				["/services", nav("services")],
				["/compare", nav("compare")],
				["/download", nav("download")],
			],
		},
		{
			id: "developers",
			links: [
				[route("docs"), nav("docs")],
				["/get-started", nav("getStarted")],
				[route("docs.$slug", { slug: "cli" }), "CLI"],
				["/configure", nav("configure")],
				["/changelog", nav("changelog")],
			],
		},
		{
			id: "community",
			links: [
				["/contribute", nav("contribute")],
				[repository.issues, t("issues")],
				["/donate", nav("donate")],
				["/support", nav("support")],
				["/faq", nav("faq")],
			],
		},
		{
			id: "project",
			links: [
				["/about", nav("about")],
				["/contact", nav("contact")],
				[githubRepo, t("repository")],
			],
		},
		{
			id: "legal",
			links: [
				["/privacy", nav("privacy")],
				["/terms", nav("terms")],
				["/license", nav("license")],
				...(siteInformation.securityContact
					? [["/security", nav("security")]]
					: []),
			],
		},
	] as const;
	return (
		<footer className="site-footer">
			<div className="page-container">
				<div className="footer-main">
					<div className="footer-brand">
						<Brand />
						<p>{t("description")}</p>
						<div className="footer-socials">
							<a
								{...external}
								href={githubRepo}
								className="icon-button"
								aria-label="GitHub"
							>
								<GitHub className="size-[18px]" aria-hidden="true" />
							</a>
							<a
								{...external}
								href={`https://instagram.com/${process.env.NEXT_PUBLIC_TRIOOO_INSTAGRAM}`}
								className="icon-button"
								aria-label="Instagram"
							>
								<Instagram className="size-[18px]" aria-hidden="true" />
							</a>
						</div>
					</div>
					{columns.map(({ id, links }) => (
						<nav key={id} aria-labelledby={`footer-${id}`}>
							<h2 id={`footer-${id}`}>{t(id)}</h2>
							<ul>
								{links.map(([href, label]) => (
									<li key={href}>
										{href.startsWith("http") ? (
											<a {...external} href={href}>
												{label}
											</a>
										) : (
											<Link href={href}>{label}</Link>
										)}
									</li>
								))}
								{id === "legal" && (
									<li>
										<CookiePreferencesButton />
									</li>
								)}
							</ul>
						</nav>
					))}
				</div>
				<div className="footer-bottom">
					<span>
						© {new Date().getFullYear()} LocDev ·{" "}
						<Link href="/changelog">{appVersion}</Link> ·{" "}
						<Link href="/license">{t("rights")}</Link>
					</span>
					<a
						{...external}
						className="footer-maker"
						href={`${process.env.NEXT_PUBLIC_TRIOOO_SITE_URL}?ref=${encodeURIComponent("https://locdev.app")}`}
					>
						{t("maintainedBy")}
						<TrioooLogo className="w-[62px]" role="img" aria-label="triooo" />
					</a>
					<a href="#main-content" className="footer-back">
						{t("back")}
						<ArrowUp size={14} aria-hidden="true" />
					</a>
				</div>
			</div>
		</footer>
	);
}
