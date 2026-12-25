import { ArrowRight, ArrowUpRight } from "lucide-react";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { WaveField } from "@/components/animations/wave-field";
import { Link } from "@/i18n/navigation";
import { repository } from "@/lib/repository";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { siteInformation } from "@/lib/site-information";
import "../../../styles/project.css";

export const generateMetadata = pageMetadata("contact");

export default async function ContactPage({ params }: LocaleParams) {
	setRequestLocale((await params).locale);
	const t = await getTranslations("Contact");
	const channels = [
		{ key: "github", href: repository.issues, external: true },
		{ key: "support", href: "/support", external: false },
		{ key: "triooo", href: "https://triooo.com.br", external: true },
	] as const;
	return (
		<div className="contact">
			<WaveField />
			<div className="page-container">
				<header>
					<h1 className="display">{t("title")}</h1>
					<p className="lead">{t("body")}</p>
				</header>
				<ul>
					{channels.map(({ key, href, external }) => {
						const content = (
							<>
								<h2 className="section-heading">{t(`${key}Title`)}</h2>
								<p>{t(`${key}Body`)}</p>
								<span className="text-link">
									{t(`${key}Action`)}
									{external ? (
										<ArrowUpRight size={16} aria-hidden="true" />
									) : (
										<ArrowRight size={16} aria-hidden="true" />
									)}
								</span>
							</>
						);
						return (
							<li key={key}>
								{external ? (
									<a href={href} target="_blank" rel="noopener noreferrer">
										{content}
									</a>
								) : (
									<Link href={href}>{content}</Link>
								)}
							</li>
						);
					})}
				</ul>
				{siteInformation.securityContact && (
					<p className="contact-security">
						<strong>{t("securityTitle")}</strong> {t("securityBody")}{" "}
						<Link href="/security" className="text-link">
							{t("securityAction")}
							<ArrowRight size={15} aria-hidden="true" />
						</Link>
					</p>
				)}
			</div>
		</div>
	);
}
