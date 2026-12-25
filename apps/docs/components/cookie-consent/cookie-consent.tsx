"use client";

import { Dialog } from "@base-ui/react/dialog";
import { X } from "lucide-react";
import { useTranslations } from "next-intl";
import { useCallback, useEffect, useRef, useState } from "react";
import { Checkbox } from "@/components/ui/checkbox";
import { Link } from "@/i18n/navigation";
import {
	type CookiePreferences,
	consentEvent,
	consentKey,
	dismissalKey,
	parseCookiePreferences,
} from "./preferences";

const openPreferencesEvent = "locdev:cookie-preferences";

function readStorage(persistent: boolean, key: string) {
	try {
		return (persistent ? localStorage : sessionStorage).getItem(key);
	} catch {
		return null;
	}
}

export function CookieConsent() {
	const t = useTranslations("Cookies");
	const [ready, setReady] = useState(false);
	const [banner, setBanner] = useState(false);
	const [open, setOpen] = useState(false);
	const [remember, setRemember] = useState(true);
	const [analytics, setAnalytics] = useState(false);
	const [storageFailed, setStorageFailed] = useState(false);
	const opener = useRef<HTMLElement | null>(null);
	useEffect(() => {
		const sync = () => {
			const saved =
				parseCookiePreferences(readStorage(false, consentKey)) ??
				parseCookiePreferences(readStorage(true, consentKey));
			setRemember(saved?.remember ?? true);
			setAnalytics(saved?.analytics ?? false);
			setBanner(!saved && readStorage(false, dismissalKey) !== "1");
			setReady(true);
		};
		sync();
		const onStorage = (event: StorageEvent) => {
			if (event.key === consentKey || event.key === null) sync();
		};
		window.addEventListener("storage", onStorage);
		return () => window.removeEventListener("storage", onStorage);
	}, []);
	useEffect(() => {
		if (!storageFailed) return;
		const timer = window.setTimeout(() => setStorageFailed(false), 6000);
		return () => window.clearTimeout(timer);
	}, [storageFailed]);
	function dismiss() {
		// Closing the notice never grants consent.
		try {
			sessionStorage.setItem(dismissalKey, "1");
		} catch {
			/* Dismissal still applies to this page. */
		}
		setBanner(false);
	}
	function save(persist: boolean, withAnalytics: boolean) {
		const preference: CookiePreferences = {
			version: 1,
			necessary: true,
			remember: persist,
			analytics: withAnalytics,
			updatedAt: Date.now(),
		};
		let written = false;
		try {
			const target = persist ? localStorage : sessionStorage;
			target.setItem(consentKey, JSON.stringify(preference));
			written = true;
		} catch {
			/* Keep the current choice in component state if storage is unavailable. */
		}
		try {
			(persist ? sessionStorage : localStorage).removeItem(consentKey);
		} catch {
			/* Storage access can be restricted independently. */
		}
		try {
			sessionStorage.removeItem(dismissalKey);
		} catch {
			/* No effect on the saved choice. */
		}
		setRemember(persist);
		setAnalytics(withAnalytics);
		window.dispatchEvent(new CustomEvent(consentEvent, { detail: preference }));
		setStorageFailed(!written);
		setBanner(false);
		setOpen(false);
	}
	const customize = useCallback((button: HTMLElement) => {
		opener.current = button;
		setOpen(true);
	}, []);
	useEffect(() => {
		const onOpen = (event: Event) =>
			customize((event as CustomEvent<HTMLElement>).detail);
		window.addEventListener(openPreferencesEvent, onOpen);
		return () => window.removeEventListener(openPreferencesEvent, onOpen);
	}, [customize]);
	if (!ready) return null;
	return (
		<>
			{banner && (
				<aside className="cookie-bar" aria-labelledby="cookie-notice-title">
					<p>
						<strong id="cookie-notice-title">{t("title")}</strong>
						<span>
							{t("body")} <Link href="/privacy">{t("privacy")}</Link>
						</span>
					</p>
					<div className="cookie-actions">
						<button
							type="button"
							className="btn-outline small"
							onClick={() => save(true, false)}
						>
							{t("necessaryOnly")}
						</button>
						<button
							type="button"
							className="btn-outline small"
							onClick={() => save(true, true)}
						>
							{t("consent")}
						</button>
						<button
							type="button"
							className="cookie-customize"
							onClick={(event) => customize(event.currentTarget)}
						>
							{t("customize")}
						</button>
						<button
							type="button"
							className="icon-button"
							aria-label={t("close")}
							onClick={dismiss}
						>
							<X size={16} />
						</button>
					</div>
				</aside>
			)}
			{storageFailed && (
				<p className="cookie-storage-notice" role="status">
					{t("storageUnavailable")}
				</p>
			)}
			<Dialog.Root open={open} onOpenChange={setOpen}>
				<Dialog.Portal>
					<Dialog.Backdrop
						data-slot="dialog-overlay"
						className="fixed inset-0"
					/>
					<Dialog.Popup
						data-slot="dialog-content"
						className="cookie-dialog"
						finalFocus={() =>
							opener.current?.isConnected ? opener.current : true
						}
					>
						<div className="cookie-dialog-top">
							<Dialog.Title>{t("preferencesTitle")}</Dialog.Title>
							<Dialog.Close
								className="icon-button"
								aria-label={t("closePanel")}
							>
								<X size={18} />
							</Dialog.Close>
						</div>
						<Dialog.Description>{t("preferencesBody")}</Dialog.Description>
						<div className="cookie-options">
							<div>
								<span>
									<strong>{t("functional")}</strong>
									<small>{t("functionalBody")}</small>
									<code>NEXT_LOCALE · theme</code>
								</span>
								<em>{t("alwaysOn")}</em>
							</div>
							<label htmlFor="cookie-analytics-choice">
								<span>
									<strong>{t("analytics")}</strong>
									<small>{t("optionalBody")}</small>
								</span>
								<Checkbox
									id="cookie-analytics-choice"
									checked={analytics}
									onCheckedChange={setAnalytics}
								/>
							</label>
							<label htmlFor="cookie-remember-choice">
								<span>
									<strong>{t("remember")}</strong>
									<small>{t("rememberBody")}</small>
								</span>
								<Checkbox
									id="cookie-remember-choice"
									checked={remember}
									onCheckedChange={setRemember}
								/>
							</label>
						</div>
						<div className="cookie-dialog-actions">
							<Link href="/privacy" onClick={() => setOpen(false)}>
								{t("privacy")}
							</Link>
							<button
								type="button"
								className="btn-ember small"
								onClick={() => save(remember, analytics)}
							>
								{t("save")}
							</button>
						</div>
					</Dialog.Popup>
				</Dialog.Portal>
			</Dialog.Root>
		</>
	);
}

/** Reopens the preferences panel (footer and privacy page). */
export function CookiePreferencesButton({ className }: { className?: string }) {
	const t = useTranslations("Cookies");
	return (
		<button
			type="button"
			className={className}
			onClick={(event) =>
				window.dispatchEvent(
					new CustomEvent(openPreferencesEvent, {
						detail: event.currentTarget,
					}),
				)
			}
		>
			{t("reopen")}
		</button>
	);
}
