<script lang="ts">
	import { yearLabel } from '$lib/utils/year-ticks';
	import { hoverYear, pointerX } from '$lib/utils/timeline-chart';
	import {
		BASELINE_PX,
		BOTTOM_PX,
		GAP_PX,
		TEXT_PX,
		TOP_PX,
		YEAR_BASELINE_PX,
		yearAxis,
		type EndName,
		type Gridline,
		type PlotLayout,
		type ReadoutRow
	} from '$lib/utils/timeline-layout';
	import TimelineLegend from './TimelineLegend.svelte';
	import TimelineNames from './TimelineNames.svelte';
	import TimelineReadout from './TimelineReadout.svelte';

	// A timeline view's plot where `layout` places it across `width`: `height` tall, or under `aspect`
	// as wide per tall as a line view is, its height measured into `height`. Its gridlines and their
	// labels (`faint` for a rank axis's), the years under it, the view's lines (the default slot, told
	// the line brought forward, `focus`) and their names beside it (`TimelineNames`). A hovered year
	// gets a crosshair, what the view marks on it (the `hover` slot) and a readout of the lines with a
	// rank or a value; or, when `compact`, a legend under the plot names every line and reads out the
	// hovered year, else the last, an entry tapped bringing its line forward. `rowsAt` lists a year's
	// lines, `noteAt` what follows the year.
	export let width: number;
	export let height: number;
	export let aspect = false;
	export let layout: PlotLayout;
	export let startYear: number;
	export let label: string;
	export let gridlines: Gridline[];
	export let faint = false;
	export let names: EndName[];
	export let compact: boolean;
	export let rowsAt: (i: number) => ReadoutRow[];
	export let noteAt: (i: number) => string | undefined = () => undefined;

	interface $$Slots {
		default: { focus: number | null };
		hover: { year: number };
	}

	let measured = 0;
	let hover: number | null = null;
	let focus: number | null = null;

	$: if (aspect) height = measured;
	$: ({ from, hi, left, plotW, x } = layout);
	$: bottom = height - BOTTOM_PX;
	$: years = yearAxis(from, hi, plotW, startYear);
	$: shownYear = hover ?? hi;

	function point(e: PointerEvent) {
		hover = hoverYear(pointerX(e), left, plotW, from, hi);
	}
</script>

<div
	class="plot"
	class:aspect
	bind:clientWidth={width}
	bind:clientHeight={measured}
	style:height={aspect ? null : `${height}px`}
	style:font-size="{TEXT_PX}px"
>
	{#if plotW > 0 && bottom > TOP_PX}
		<svg
			{width}
			{height}
			role="img"
			aria-label={label}
			on:pointermove={point}
			on:pointerdown={point}
			on:pointerleave={() => (hover = null)}
		>
			{#each gridlines as g, i (i)}
				<line
					class="grid"
					class:ref={g.ref}
					class:faint
					x1={left}
					x2={left + plotW}
					y1={g.y}
					y2={g.y}
				/>
				<text class="tick" x={left - GAP_PX} y={g.y + BASELINE_PX} text-anchor="end">{g.label}</text
				>
			{/each}
			{#each years.years as i (i)}
				<text class="tick" x={x(i)} y={height - YEAR_BASELINE_PX} text-anchor="middle"
					>{yearLabel(startYear + i, years.step)}</text
				>
			{/each}

			<slot {focus} />

			{#if !compact}
				<TimelineNames
					{names}
					edge={left + plotW}
					top={TOP_PX}
					{bottom}
					width={layout.nameW}
					bind:focus
				/>
			{/if}

			{#if hover != null}
				<line class="crosshair" x1={x(hover)} x2={x(hover)} y1={TOP_PX} y2={bottom} />
				<slot name="hover" year={hover} />
			{/if}
		</svg>
		{#if hover != null && !compact}
			<TimelineReadout
				year={startYear + hover}
				note={noteAt(hover)}
				rows={rowsAt(hover).filter((r) => r.rank != null || r.value != null)}
				x={x(hover)}
				before={x(hover) > left + plotW / 2}
				{width}
			/>
		{/if}
	{/if}
</div>
{#if compact}
	<TimelineLegend
		year={startYear + shownYear}
		note={noteAt(shownYear)}
		rows={rowsAt(shownYear)}
		bind:focus
	/>
{/if}

<style>
	.plot {
		position: relative;
		width: 100%;
	}

	.plot.aspect {
		aspect-ratio: 2.2;
		min-height: 200px;
	}

	svg {
		display: block;
		overflow: visible;
		touch-action: pan-y;
	}

	.grid {
		stroke: currentColor;
		stroke-width: 1;
		opacity: 0.12;
	}

	.grid.faint {
		opacity: 0.06;
	}

	.grid.ref {
		opacity: 0.4;
	}

	.tick {
		fill: currentColor;
		opacity: 0.6;
	}

	.crosshair {
		stroke: currentColor;
		stroke-width: 1;
		opacity: 0.35;
	}
</style>
