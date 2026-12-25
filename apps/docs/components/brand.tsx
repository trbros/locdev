import Image from "next/image";
import { useTranslations } from "next-intl";
import { Link } from "@/i18n/navigation";

/** The official PNG mark, used as is. public/logo.png is written by
 *  `pnpm icons` in apps/desktop from apps/desktop/branding/logo.png. */
export function LogoMark({ size = 34 }: { size?: number }) {
	return (
		<Image
			src="/logo.png"
			alt=""
			draggable={false}
			width={size}
			height={size}
			className="select-none"
		/>
	);
}

export function Brand() {
	const l = useTranslations("Labels");
	return (
		<Link
			href="/"
			prefetch={false}
			className="brand"
			aria-label={l("brandHome")}
		>
			<LogoMark />
			<span>
				locdev<b>.</b>
			</span>
		</Link>
	);
}
