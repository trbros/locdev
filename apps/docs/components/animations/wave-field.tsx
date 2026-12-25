"use client";

import { useEffect, useRef } from "react";
import { cn } from "@/lib/utils";

type Point = readonly [number, number];
type Curve = readonly [Point, Point, Point, Point];
type Spark = { curve: number; side: 0 | 1; t: number; speed: number };

const LINES = 60;
const FRAME = 1000 / 30;

/** The dotted contour lines of one side; the other side is mirrored. */
function contours(width: number, center: number, side: 0 | 1): Curve[] {
	const reach = Math.min(width * 0.48, 790);
	const strength = width < 740 ? 0.42 : 1;
	return Array.from({ length: LINES }, (_, i) => {
		const k = i / LINES;
		const y = center - (side ? 143 : 190) * strength + k * 205 * strength;
		return [
			[-5, y],
			[reach * 0.34, y + (side ? 132 : -195) * strength],
			[reach * 0.5, center + (side ? -265 : 220) * strength + k * 160],
			[reach, center + 100 + k * 48],
		];
	});
}

function pointAt([a, b, c, d]: Curve, t: number): Point {
	const u = 1 - t;
	const mix = (i: 0 | 1) =>
		u * u * u * a[i] +
		3 * u * u * t * b[i] +
		3 * u * t * t * c[i] +
		t * t * t * d[i];
	return [mix(0), mix(1)];
}

/** Fits the backing store to the element and returns a scaled context. */
function prepare(canvas: HTMLCanvasElement) {
	const context = canvas.getContext("2d");
	const { clientWidth: width, clientHeight: height } = canvas;
	const density = Math.min(2, window.devicePixelRatio || 1);
	canvas.width = Math.round(width * density);
	canvas.height = Math.round(height * density);
	context?.scale(density, density);
	return { context, width, height };
}

/** LocDev's signature: topographic dotted waves flowing into the page's focal
 *  point (`[data-wave-anchor]` in the same section, else 62% of its height).
 *
 *  The lines are painted once per size and theme, when the browser is idle; a
 *  second, nearly empty canvas moves a few lights along them. It stops while
 *  off screen or in a hidden tab, and never starts with reduced motion. */
export function WaveField({
	className,
	sparks = 26,
}: {
	className?: string;
	sparks?: number;
}) {
	const root = useRef<HTMLDivElement>(null);
	const lines = useRef<HTMLCanvasElement>(null);
	const lights = useRef<HTMLCanvasElement>(null);

	useEffect(() => {
		const host = root.current;
		const base = lines.current;
		const live = lights.current;
		if (!host || !base || !live) return;
		const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
		let curves: [Curve[], Curve[]] = [[], []];
		let width = 0;
		let visible = false;
		let frame = 0;
		let last = 0;
		let layer: ReturnType<typeof prepare> | null = null;
		const lit: Spark[] = Array.from({ length: sparks }, (_, i) => ({
			curve: (i * 23) % LINES,
			side: (i % 2) as 0 | 1,
			t: (i * 0.137) % 1,
			speed: 0.035 + ((i * 7) % 5) * 0.007,
		}));

		function paint() {
			if (!host || !base || !live) return;
			const { context, width: w } = prepare(base);
			if (!context || !w) return;
			width = w;
			const anchor = host.parentElement?.querySelector("[data-wave-anchor]");
			const top = base.getBoundingClientRect().top;
			const center = anchor
				? anchor.getBoundingClientRect().top - top
				: base.clientHeight * 0.62;
			const light = document.documentElement.classList.contains("light");
			const strength = w < 740 ? 0.42 : 1;
			curves = [contours(w, center, 0), contours(w, center, 1)];
			for (const side of [0, 1] as const) {
				context.save();
				if (side) {
					context.translate(w, 0);
					context.scale(-1, 1);
				}
				curves[side].forEach(([a, b, c, d], i) => {
					const k = i / LINES;
					const fade = context.createLinearGradient(
						0,
						a[1],
						d[0],
						center + 100,
					);
					fade.addColorStop(
						0,
						`rgba(255, ${Math.floor(63 + 85 * (1 - k))}, ${42 + Math.floor(k * 40)}, ${(light ? 0.4 : 0.65) * strength})`,
					);
					fade.addColorStop(1, "rgba(255, 89, 0, 0)");
					context.beginPath();
					context.moveTo(...a);
					context.bezierCurveTo(...b, ...c, ...d);
					context.strokeStyle = fade;
					context.lineWidth = 0.9;
					context.lineCap = "round";
					context.setLineDash([1, 4 + k * 2]);
					context.stroke();
				});
				context.restore();
			}
			layer = prepare(live);
			host.dataset.painted = "true";
		}

		function tick(now: number) {
			frame = requestAnimationFrame(tick);
			if (now - last < FRAME || !layer?.context) return;
			const elapsed = last ? Math.min(now - last, 100) / 1000 : 0;
			last = now;
			const { context, height } = layer;
			context.clearRect(0, 0, width, height);
			const light = document.documentElement.classList.contains("light");
			for (const spark of lit) {
				spark.t = (spark.t + spark.speed * elapsed) % 1;
				const curve = curves[spark.side][spark.curve];
				if (!curve) continue;
				const [x, y] = pointAt(curve, spark.t);
				const glow = Math.sin(Math.PI * spark.t) * (light ? 0.75 : 0.9);
				context.beginPath();
				context.arc(spark.side ? width - x : x, y, 1.5, 0, Math.PI * 2);
				context.fillStyle = light
					? `rgba(214, 74, 23, ${glow})`
					: `rgba(255, 190, 150, ${glow})`;
				context.fill();
			}
		}
		function sync() {
			cancelAnimationFrame(frame);
			last = 0;
			const run =
				visible && !document.hidden && !reduced.matches && width >= 740;
			if (host) host.dataset.moving = String(run);
			if (run) frame = requestAnimationFrame(tick);
			else layer?.context?.clearRect(0, 0, width, layer.height);
		}
		function redraw() {
			paint();
			sync();
		}

		const idle = window.requestIdleCallback
			? window.requestIdleCallback(redraw, { timeout: 1200 })
			: window.setTimeout(redraw, 200);
		let resize = 0;
		const sizes = new ResizeObserver(() => {
			if (!host.dataset.painted || base.clientWidth === width) return;
			clearTimeout(resize);
			resize = window.setTimeout(redraw, 120);
		});
		sizes.observe(host);
		const view = new IntersectionObserver(([entry]) => {
			visible = entry.isIntersecting;
			sync();
		});
		view.observe(host);
		const theme = new MutationObserver(() => host.dataset.painted && redraw());
		theme.observe(document.documentElement, { attributeFilter: ["class"] });
		document.addEventListener("visibilitychange", sync);
		reduced.addEventListener("change", sync);
		return () => {
			if (window.cancelIdleCallback) window.cancelIdleCallback(idle);
			else clearTimeout(idle);
			clearTimeout(resize);
			cancelAnimationFrame(frame);
			sizes.disconnect();
			view.disconnect();
			theme.disconnect();
			document.removeEventListener("visibilitychange", sync);
			reduced.removeEventListener("change", sync);
		};
	}, [sparks]);

	return (
		<div ref={root} className={cn("wave-field", className)} aria-hidden="true">
			<canvas ref={lines} />
			<canvas ref={lights} />
		</div>
	);
}
