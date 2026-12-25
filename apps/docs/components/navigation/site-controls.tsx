"use client";
import { Check, Globe, Moon, Sun } from "lucide-react";
import Image from "next/image";
import { useLocale, useTranslations } from "next-intl";
import { useTheme } from "next-themes";
import { useEffect, useState } from "react";
import {
	DropdownMenu,
	DropdownMenuContent,
	DropdownMenuItem,
	DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { localizedPathname } from "@/i18n/locales";
import { usePathname } from "@/i18n/navigation";
export function ThemeSwitch() {
	const { resolvedTheme, setTheme } = useTheme();
	const t = useTranslations("Nav");
	const [mounted, setMounted] = useState(false);
	useEffect(() => setMounted(true), []);
	const light = mounted && resolvedTheme === "light";
	return (
		<button
			type="button"
			className="icon-button"
			aria-label={light ? t("darkTheme") : t("lightTheme")}
			onClick={() => setTheme(light ? "dark" : "light")}
		>
			{light ? <Moon size={18} /> : <Sun size={18} />}
		</button>
	);
}

export function LocaleSwitcher() {
	const t = useTranslations("Nav");
	const locale = useLocale();
	const pathname = usePathname();
	const [locationSuffix, setLocationSuffix] = useState("");
	const languages = [
		{ code: "pt-BR", name: "Português (Brasil)", flag: "br" },
		{ code: "en", name: "English", flag: "us" },
		{ code: "es", name: "Español", flag: "es" },
		{ code: "ja", name: "日本語", flag: "jp" },
	] as const;
	return (
		<DropdownMenu
			onOpenChange={(open) => {
				if (open)
					setLocationSuffix(window.location.search + window.location.hash);
			}}
		>
			<DropdownMenuTrigger
				className="locale-trigger"
				aria-label={`${t("language")}: ${locale.slice(0, 2).toUpperCase()}`}
			>
				<Globe size={16} aria-hidden="true" />
				{locale.slice(0, 2).toUpperCase()}
			</DropdownMenuTrigger>
			<DropdownMenuContent align="end">
				{languages.map(({ code, name, flag }) => (
					<DropdownMenuItem
						key={code}
						nativeButton={false}
						render={
							<a href={localizedPathname(pathname, code) + locationSuffix} />
						}
					>
						<Image
							src={`/flags/nucleo/${flag}.svg`}
							width={24}
							height={24}
							className="size-6 shrink-0"
							alt=""
							aria-hidden="true"
						/>
						{name}
						{locale === code && (
							<Check size={14} className="ml-auto text-ember" />
						)}
					</DropdownMenuItem>
				))}
			</DropdownMenuContent>
		</DropdownMenu>
	);
}
