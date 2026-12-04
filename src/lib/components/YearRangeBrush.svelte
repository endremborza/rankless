<script lang="ts">
	import type { ValueType } from '$lib/wire/rankless_trees/metrics';
	import {
		brushMode,
		drawn,
		fitAxis,
		linePath,
		MIN_ZOOM_YEARS,
		type BrushMode
	} from '$lib/utils/timeline-chart';

	// The overview under a timeline: `values` over its years, with the shown years marked on them.
	// Dragging across it marks other years, dragging a narrower mark moves it, dragging an edge
	// stretches it; from the keyboard the arrows move the mark and up and down narrow and widen it.
	// A mark spans at most `maxSpan` years past its first; `mark` is handed each new one.
	export let values: (number | null)[];
	export let type: ValueType['type'];
	export let range: [number, number];
	export let mark: (range: [number, number]) => void;
	export let startYear: number;
	export let maxSpan: number;

	const HEIGHT_PX = 30;
	const SPAN = MIN_ZOOM_YEARS - 1;

	let width = 0;
	let drag: { mode: BrushMode; anchor: number; start: [number, number] } | null = null;

	$: n = values.length;
	$: step = n > 1 ? width / (n - 1) : width;
	$: axis = fitAxis(
		type,
		values.filter((v): v is number => drawn(type, v))
	);
	$: path = linePath(
		values.map((v, i) =>
			drawn(type, v) ? [i * step, HEIGHT_PX - 3 - axis.at(v) * (HEIGHT_PX - 6)] : null
		)
	);
	$: [xLo, xHi] = range.map((i) => i * step);

	function at(e: PointerEvent): { x: number; i: number } {
		const x = e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
		return { x, i: Math.round(Math.min(Math.max(x / step, 0), n - 1)) };
	}

	function down(e: PointerEvent) {
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
		const { x, i } = at(e);
		const zoomed = range[0] > 0 || range[1] < n - 1;
		drag = { mode: brushMode(x, xLo, xHi, zoomed), anchor: i, start: range };
	}

	function move(e: PointerEvent) {
		if (!drag) return;
		const { i } = at(e);
		const [lo, hi] = drag.start;
		if (drag.mode === 'move') mark(shifted(drag.start, i - drag.anchor));
		else if (drag.mode === 'lo') mark([Math.max(0, hi - maxSpan, Math.min(i, hi - SPAN)), hi]);
		else if (drag.mode === 'hi') mark([lo, Math.min(n - 1, lo + maxSpan, Math.max(i, lo + SPAN))]);
		else if (Math.abs(i - drag.anchor) >= SPAN) {
			const to =
				drag.anchor + Math.sign(i - drag.anchor) * Math.min(Math.abs(i - drag.anchor), maxSpan);
			mark([Math.min(to, drag.anchor), Math.max(to, drag.anchor)]);
		}
	}

	function key(e: KeyboardEvent) {
		const [lo, hi] = range;
		const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
		if (step) mark(shifted(range, step));
		else if (e.key === 'ArrowUp' && hi - lo - 2 >= SPAN) mark([lo + 1, hi - 1]);
		else if (e.key === 'ArrowDown' && hi - lo + 2 <= maxSpan)
			mark([Math.max(0, lo - 1), Math.min(n - 1, hi + 1)]);
		else return;
		e.preventDefault();
	}

	// The range moved by `d` years, stopping at either end.
	function shifted([lo, hi]: [number, number], d: number): [number, number] {
		const by = Math.min(Math.max(d, -lo), n - 1 - hi);
		return [lo + by, hi + by];
	}
</script>

<div class="brush" bind:clientWidth={width}>
	{#if width > 0}
		<svg
			{width}
			height={HEIGHT_PX}
			class:dragging={drag != null}
			role="slider"
			tabindex="0"
			aria-label="Years shown"
			aria-valuemin={startYear}
			aria-valuemax={startYear + n - 1}
			aria-valuenow={startYear + range[0]}
			aria-valuetext="{startYear + range[0]}–{startYear + range[1]}"
			on:keydown={key}
			on:pointerdown={down}
			on:pointermove={move}
			on:pointerup={() => (drag = null)}
			on:pointercancel={() => (drag = null)}
		>
			<rect class="track" x="0" y="0" {width} height={HEIGHT_PX} />
			<path class="overview" d={path} />
			<rect class="window" x={xLo} y="0" width={xHi - xLo} height={HEIGHT_PX} />
			{#each [xLo, xHi] as x, i (i)}
				<line class="edge" x1={x} x2={x} y1="0" y2={HEIGHT_PX} />
			{/each}
		</svg>
	{/if}
</div>

<style>
	.brush {
		width: 100%;
	}

	svg {
		display: block;
		overflow: visible;
		cursor: crosshair;
		touch-action: none;
		user-select: none;
	}

	svg.dragging {
		cursor: grabbing;
	}

	svg:focus {
		outline: none;
	}

	svg:focus-visible {
		outline: 2px solid rgb(var(--color-range-15));
		outline-offset: 2px;
	}

	.track {
		fill: rgba(var(--color-range-15), 0.05);
	}

	.overview {
		fill: none;
		stroke: currentColor;
		stroke-width: 1.2;
		stroke-linecap: round;
		opacity: 0.45;
	}

	.window {
		fill: rgba(var(--color-range-15), 0.16);
		cursor: grab;
	}

	.edge {
		stroke: rgb(var(--color-range-15));
		stroke-width: 2;
		cursor: ew-resize;
	}
</style>
