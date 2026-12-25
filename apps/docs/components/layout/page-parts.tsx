import type { ReactNode } from "react";
import { cn } from "@/lib/utils";

/** The opening of an internal page. `aside` sits beside the title on wide
 *  screens; without it the title takes the width. */
export function PageHead({
	title,
	body,
	actions,
	aside,
	className,
}: {
	title: ReactNode;
	body?: ReactNode;
	actions?: ReactNode;
	aside?: ReactNode;
	className?: string;
}) {
	return (
		<header className={cn("page-head", className)}>
			<div className="page-container" data-aside={Boolean(aside)}>
				<div>
					<h1 className="display">{title}</h1>
					{body && <p className="lead">{body}</p>}
					{actions && <div className="actions">{actions}</div>}
				</div>
				{aside}
			</div>
		</header>
	);
}

/** The closing strip: where to go from here. */
export function PageNext({
	title,
	body,
	children,
}: {
	title: ReactNode;
	body?: ReactNode;
	children: ReactNode;
}) {
	return (
		<section className="page-next">
			<div className="page-container">
				<div>
					<h2 className="section-heading">{title}</h2>
					{body && <p className="lead">{body}</p>}
				</div>
				<div className="actions">{children}</div>
			</div>
		</section>
	);
}
