"use client";
import { useTranslations } from "next-intl";
import { CommandBlock } from "@/components/ui/command-block";
import { locdevSupport, type StackService } from "@/lib/stack-services";

export function ServiceDetails({ service }: { service: StackService }) {
	const t = useTranslations("Services");
	return (
		<section>
			<p>{t(`supportNote.${locdevSupport(service.id)}`)}</p>
			<p>
				<strong>{t("requires")}</strong> {t(`requirements.${service.id}`)}
			</p>
			{service.command ? (
				<>
					<p>{t("example", { module: "<module>" })}</p>
					<CommandBlock command={service.command} />
				</>
			) : (
				<p>{t(service.mode === "embedded" ? "embeddedNote" : "customNote")}</p>
			)}
		</section>
	);
}
