import {
	ArrowRight,
	Check,
	Lock,
	Paperclip,
	Share2,
	TriangleAlert,
} from "lucide-react";
import { getTranslations } from "next-intl/server";
import type { ReactNode } from "react";
import { Link } from "@/i18n/navigation";
import type { DocSlug } from "@/lib/docs-labels";
import { route } from "@/lib/routes.generated";

const cells = [
	{ id: "domains", doc: "domains" },
	{ id: "https", doc: "https" },
	{ id: "runtimes", doc: "runtimes" },
	{ id: "debug", doc: "debug-center" },
	{ id: "database", doc: "database" },
	{ id: "mailbox", doc: "mailbox" },
	{ id: "tunnels", doc: "tunnels" },
	{ id: "services", doc: "services" },
	{ id: "doctor", doc: "doctor" },
] as const satisfies readonly { id: string; doc: DocSlug }[];

/** One ruled sheet instead of separate cards; each cell draws its own part of
 *  the environment with the same kind of data the app shows. */
export async function FeatureBento() {
	const t = await getTranslations("Home.features");
	const p = await getTranslations("Home.playground");
	const site = (await getTranslations("Labels"))("exampleSite");
	const demos: Record<(typeof cells)[number]["id"], ReactNode> = {
		domains: (
			<div className="demo-routes">
				{[
					[site, "Laravel", 8100],
					[`api.${site}`, "FastAPI", 8101],
					["blog", "Next.js", 8102],
				].map(([name, stack, port], index) => (
					<div key={port} style={{ animationDelay: `${index * 0.9}s` }}>
						<code>
							<b>{name}</b>.test
						</code>
						<i aria-hidden="true" />
						<code>:{port}</code>
						<span>{stack}</span>
					</div>
				))}
			</div>
		),
		https: (
			<div className="demo-cert">
				<p>
					<Lock size={15} aria-hidden="true" />
					<code>https://{site}.test</code>
				</p>
				<dl>
					<dt>{t("https.issuer")}</dt>
					<dd>LocDev Local CA</dd>
					<dt>{t("https.valid")}</dt>
					<dd>
						<code>.test</code> <code>.localhost</code>
					</dd>
				</dl>
				<span>
					<Check size={14} aria-hidden="true" />
					{t("https.trusted")}
				</span>
			</div>
		),
		runtimes: (
			<table className="demo-runtimes">
				<thead>
					<tr>
						<th scope="col">Site</th>
						<th scope="col">PHP</th>
						<th scope="col">Node.js</th>
					</tr>
				</thead>
				<tbody>
					{[
						[site, "8.3", "22"],
						["blog", null, "24"],
						["wp-agency", "8.1", null],
					].map(([name, php, node]) => (
						<tr key={name}>
							<th scope="row">{name}</th>
							{[php, node].map((version, index) => (
								<td key={index === 0 ? "php" : "node"}>
									{version ? <code>{version}</code> : "–"}
								</td>
							))}
						</tr>
					))}
				</tbody>
			</table>
		),
		debug: (
			<div className="demo-debug">
				<ol>
					{[
						["danger", "exception", "QueryException: connection refused"],
						["signal", "dump", "App\\Models\\Order {#1842}"],
						["danger", "http", "500 POST /checkout"],
						["amber", "log", "Deprecated: strlen(): Passing null"],
					].map(([tone, kind, text]) => (
						<li key={text} data-tone={tone}>
							<span>{kind}</span>
							<code>{text}</code>
						</li>
					))}
				</ol>
				<p>
					<TriangleAlert size={15} aria-hidden="true" />
					{t("debug.cause")}
				</p>
			</div>
		),
		database: (
			<div className="demo-db">
				<code>
					<span className="tok-prompt">select</span> id, name{" "}
					<span className="tok-prompt">from</span> users;
				</code>
				<table>
					<tbody>
						{[
							[1, "Ana A."],
							[2, "Bruno B."],
							[3, "Carla C."],
						].map(([id, name]) => (
							<tr key={id}>
								<td>{id}</td>
								<td>{name}</td>
							</tr>
						))}
					</tbody>
				</table>
			</div>
		),
		mailbox: (
			<ul className="demo-mail">
				<li data-unread>
					<b>{t("mailbox.subject1")}</b>
					<span>ana@example.com</span>
				</li>
				<li>
					<b>
						{t("mailbox.subject2")}
						<Paperclip size={13} aria-hidden="true" />
					</b>
					<span>ana@example.com</span>
				</li>
			</ul>
		),
		tunnels: (
			<div className="demo-tunnel">
				<p>
					<Share2 size={14} aria-hidden="true" />
					{t("tunnels.share")} <code>{site}.test</code>
				</p>
				<code>https://calm-fox-river.trycloudflare.com</code>
			</div>
		),
		services: (
			<ul className="demo-services">
				{[
					["PostgreSQL 18", ":5433", true],
					["Valkey 9", ":6380", true],
					["MongoDB", ":27017", false],
				].map(([name, port, on]) => (
					<li key={String(name)} data-on={on}>
						<i className={`led ${on ? "led-green" : "led-off"}`} />
						<b>{name}</b>
						<code>{port}</code>
						{on && <span>{p("running")}</span>}
					</li>
				))}
			</ul>
		),
		doctor: (
			<div className="demo-doctor">
				<p>
					<span className="tok-ok">✓</span> HTTP proxy
					<small>127.0.0.1:80</small>
				</p>
				<p>
					<span className="tok-ok">✓</span> Node.js
					<small>v22.23.4</small>
				</p>
				<p>
					<span className="tok-flag">i</span> {t("doctor.dns")}
				</p>
				<p className="demo-fix">
					<span className="tok-prompt">→</span> locdev dns install
				</p>
			</div>
		),
	};
	return (
		<section className="section-pad" id="features">
			<div className="page-container">
				<div className="bento-heading">
					<h2 className="section-heading">
						{t("title")} <span>{t("accent")}</span>
					</h2>
					<Link href="/features" className="text-link">
						{t("all")}
						<ArrowRight size={15} aria-hidden="true" />
					</Link>
				</div>
				<div className="bento">
					{cells.map(({ id, doc }) => (
						<article key={id} data-cell={id}>
							<div className="bento-demo">{demos[id]}</div>
							<div className="bento-copy">
								<h3>
									<Link href={route("docs.$slug", { slug: doc })}>
										{t(`${id}.title`)}
									</Link>
								</h3>
								<p>{t(`${id}.body`)}</p>
							</div>
						</article>
					))}
				</div>
			</div>
		</section>
	);
}
