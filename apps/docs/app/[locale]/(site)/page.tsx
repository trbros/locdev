import { setRequestLocale } from "next-intl/server";
import { ClientMessages } from "@/components/client-messages";
import { FeatureBento } from "@/components/features/feature-bento";
import { CliSection } from "@/components/home/cli-section";
import { ComparisonPreview } from "@/components/home/comparison-preview";
import { FinalCta } from "@/components/home/final-cta";
import { Hero } from "@/components/home/hero";
import { HomeFaq } from "@/components/home/home-faq";
import { InstallSection } from "@/components/home/install-section";
import { OpenSource } from "@/components/home/open-source";
import { PlaygroundSection } from "@/components/home/playground-section";
import { StackWall } from "@/components/home/stack-wall";
import { JsonLd } from "@/components/json-ld";
import { type LocaleParams, pageMetadata } from "@/lib/seo";
import { homeGraph } from "@/lib/structured-data";
import "../../styles/home.css";

export const generateMetadata = pageMetadata("home");

export const revalidate = 900;

export default async function Home({ params }: LocaleParams) {
	const { locale } = await params;
	setRequestLocale(locale);
	return (
		<ClientMessages
			namespaces={["Home.cli", "Home.install", "Home.playground"]}
		>
			<JsonLd graph={await homeGraph(locale)} />
			<Hero />
			<StackWall />
			<PlaygroundSection />
			<FeatureBento />
			<CliSection />
			<ComparisonPreview />
			<OpenSource />
			<InstallSection />
			<HomeFaq />
			<FinalCta />
		</ClientMessages>
	);
}
