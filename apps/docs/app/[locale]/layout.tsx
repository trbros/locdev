import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import { notFound } from "next/navigation";
import { hasLocale, NextIntlClientProvider } from "next-intl";
import { getTranslations, setRequestLocale } from "next-intl/server";
import NextTopLoader from "nextjs-toploader";
import type { ReactNode } from "react";
import { Analytics } from "@/components/analytics";
import { clientMessages } from "@/components/client-messages";
import { CookieConsent } from "@/components/cookie-consent/cookie-consent";
import { ThemeProvider } from "@/components/theme-provider";
import { languageTags } from "@/i18n/locales";
import { routing } from "@/i18n/routing";
import { buildMetadata, siteOrigin } from "@/lib/seo";
import "../globals.css";

const sans = localFont({
	src: "../../node_modules/@fontsource-variable/instrument-sans/files/instrument-sans-latin-wght-normal.woff2",
	variable: "--font-instrument",
	weight: "400 700",
	display: "swap",
});
const mono = localFont({
	src: "../../node_modules/@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2",
	variable: "--font-jetbrains",
	weight: "100 800",
	display: "swap",
	adjustFontFallback: false,
	// Commands and version numbers only: it can wait for the first paint.
	preload: false,
});

export function generateStaticParams() {
	return routing.locales.map((locale) => ({ locale }));
}

export async function generateMetadata({
	params,
}: {
	params: Promise<{ locale: string }>;
}): Promise<Metadata> {
	const { locale } = await params;
	if (!hasLocale(routing.locales, locale)) notFound();
	const t = await getTranslations({ locale, namespace: "Seo" });
	return {
		...buildMetadata({
			locale,
			path: "/",
			title: t("home.title"),
			description: t("home.description"),
			image: "home",
		}),
		title: { default: t("home.title"), template: "%s · LocDev" },
		// Each page sets its own address; an error page must not claim another's.
		alternates: undefined,
		metadataBase: new URL(siteOrigin),
		applicationName: "LocDev",
		authors: [{ name: "triooo", url: process.env.NEXT_PUBLIC_TRIOOO_SITE_URL }],
		publisher: "triooo",
		category: "technology",
		robots: {
			index: true,
			follow: true,
			googleBot: {
				index: true,
				follow: true,
				"max-image-preview": "large",
				"max-snippet": -1,
			},
		},
		icons: {
			icon: [
				{ url: "/favicon.ico", sizes: "48x48" },
				{ url: "/icons/icon-32.png", sizes: "32x32", type: "image/png" },
				{ url: "/icons/icon-192.png", sizes: "192x192", type: "image/png" },
			],
			apple: { url: "/icons/apple-touch-icon.png", sizes: "180x180" },
		},
	};
}

export const viewport: Viewport = {
	colorScheme: "light dark",
	themeColor: [
		{ media: "(prefers-color-scheme: light)", color: "#fbfaf7" },
		{ media: "(prefers-color-scheme: dark)", color: "#14110e" },
	],
};

export default async function RootLayout({
	children,
	params,
}: {
	children: ReactNode;
	params: Promise<{ locale: string }>;
}) {
	const { locale } = await params;
	if (!hasLocale(routing.locales, locale)) notFound();
	setRequestLocale(locale);
	return (
		<html
			lang={languageTags[locale]}
			className={`dark ${sans.variable} ${mono.variable}`}
			data-scroll-behavior="smooth"
			suppressHydrationWarning
		>
			<body className="bg-background text-foreground">
				<NextTopLoader
					color="var(--ember)"
					height={2}
					showSpinner={false}
					shadow={false}
					showForHashAnchor={false}
					zIndex={2000}
				/>
				<NextIntlClientProvider messages={await clientMessages()}>
					<ThemeProvider>
						{children}
						<CookieConsent />
						<Analytics />
					</ThemeProvider>
				</NextIntlClientProvider>
			</body>
		</html>
	);
}
