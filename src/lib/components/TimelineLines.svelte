<script lang="ts">
	import type { TimelineSeries } from '$lib/wire/rankless_server/responses';
	import { gutterWidth } from '$lib/utils/cards';
	import { yearLabel } from '$lib/utils/year-ticks';
	import {
		axisLabel,
		drawn,
		firstWithValue,
		fitAxis,
		hoverYear,
		lineKey,
		linePath,
		plotX
	} from '$lib/utils/timeline-chart';
	import {
		BASELINE_PX,
		BOTTOM_PX,
		DIM_OPACITY,
		GAP_PX,
		TEXT_PX,
		TOP_PX,
		nameRoom,
		seriesColor,
		yearAxis,
		YEAR_BASELINE_PX,
		type EndName,
		type ReadoutRow
	} from '$lib/utils/timeline-layout';
	import TimelineLegend from './TimelineLegend.svelte';
	import TimelineNames from './TimelineNames.svelte';
	import TimelineReadout from './TimelineReadout.svelte';

	// A series' first `shown` lines over the years from `lo` (or the first a line has a value) to
	// `hi`, on an axis refitted to them (`fitAxis`: a multiple on a log scale, gridlines on round
	// multiples; a share from 0 to just past its largest), each line in its colour slot. Named beside
	// the plot (`TimelineNames`, at the height of each line's last value), with a readout beside a
	// hovered year; or, when `compact`, in a legend under the plot that reads out the hovered year,
	// an entry tapped bringing its line forward.
	export let series: TimelineSeries;
	export let slots: Map<string, number>;
	export let lo: number;
	export let hi: number;
	export let startYear: number;
	export let format: (v: number) => string;
	export let compact: boolean;

	let width = 0;
	let height = 0;
	let hover: number | null = null;
	let focus: number | null = null;

	$: type = series.value.type;
	$: drawnLines = series.lines.slice(0, series.shown);
	$: from = firstWithValue(
		drawnLines.map((l) => l.values),
		lo,
		hi,
		(v) => drawn(type, v ?? null)
	);
	$: axis = fitAxis(
		type,
		drawnLines.flatMap((l) =>
			l.values.slice(from, hi + 1).filter((v): v is number => drawn(type, v))
		)
	);
	$: tickLabels = axis.ticks.map((t) => axisLabel(type, t));
	$: left = gutterWidth(tickLabels, TEXT_PX, GAP_PX);
	$: room = nameRoom(width, Math.max(...drawnLines.map((l) => l.name.length)));
	$: plotW = Math.max(0, width - left - (compact ? GAP_PX : room.room));
	$: plotH = Math.max(0, height - TOP_PX - BOTTOM_PX);
	$: x = plotX(left, plotW, from, hi);
	$: y = (v: number) => TOP_PX + (1 - axis.at(v)) * plotH;

	$: lines = drawnLines.map((l, k) => {
		const shown = l.values.slice(from, hi + 1);
		const last = shown.findLastIndex((v) => drawn(type, v));
		return {
			line: l,
			k,
			entity: series.own && k === 0,
			color: seriesColor(slots.get(lineKey(l)) ?? 0),
			path: linePath(
				shown.map((v, j): [number, number] | null => (drawn(type, v) ? [x(from + j), y(v)] : null))
			),
			last
		};
	});
	$: names = lines.flatMap(({ line, k, entity, color, last }): EndName[] =>
		last < 0
			? []
			: [
					{
						k,
						text: line.name,
						line,
						entity,
						muted: false,
						color,
						y: y(line.values[from + last]!)
					}
				]
	);

	$: yearTicks = yearAxis(from, hi, plotW, startYear);

	$: rankValue = (v: number | null) => (drawn(type, v) ? v : -Infinity);
	// Every line's value in year `i`, highest first, the lines without one last.
	$: rowsAt = (i: number): ReadoutRow[] =>
		lines
			.map((l) => ({ l, v: l.line.values[i] ?? null }))
			.sort((a, b) => rankValue(b.v) - rankValue(a.v))
			.map(({ l, v }) => ({
				k: l.k,
				color: l.color,
				name: l.line.name,
				entity: l.entity,
				muted: false,
				value: drawn(type, v) ? format(v) : undefined
			}));
	$: shownYear = hover ?? hi;

	function point(e: PointerEvent) {
		const px = e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
		hover = hoverYear(px, left, plotW, from, hi);
	}
</script>

<div class="plot" bind:clientWidth={width} bind:clientHeight={height}>
	{#if plotW > 0 && plotH > 0}
		<svg
			{width}
			{height}
			role="img"
			aria-label="values by year"
			on:pointermove={point}
			on:pointerdown={point}
			on:pointerleave={() => (hover = null)}
		>
			{#each axis.ticks as t, i (i)}
				<line
					class="grid"
					class:ref={type === 'multiple' && t === 1}
					x1={left}
					x2={left + plotW}
					y1={y(t)}
					y2={y(t)}
				/>
				<text class="tick" x={left - GAP_PX} y={y(t) + BASELINE_PX} text-anchor="end"
					>{tickLabels[i]}</text
				>
			{/each}
			{#each yearTicks.years as i (i)}
				<text class="tick" x={x(i)} y={height - YEAR_BASELINE_PX} text-anchor="middle"
					>{yearLabel(startYear + i, yearTicks.step)}</text
				>
			{/each}

			{#each [...lines].reverse() as l (l.k)}
				<path
					class="line"
					class:entity={l.entity}
					style:opacity={focus != null && focus !== l.k ? DIM_OPACITY : null}
					style:--series={l.color}
					d={l.path}
				/>
			{/each}

			{#if !compact}
				<TimelineNames
					{names}
					edge={left + plotW}
					top={TOP_PX}
					bottom={TOP_PX + plotH}
					width={room.names}
					bind:focus
				/>
			{/if}

			{#if hover != null}
				<line class="crosshair" x1={x(hover)} x2={x(hover)} y1={TOP_PX} y2={TOP_PX + plotH} />
				{#each lines as l (l.k)}
					{@const v = l.line.values[hover]}
					{#if drawn(type, v)}
						<circle class="dot" style:--series={l.color} cx={x(hover)} cy={y(v)} r="3.5" />
					{/if}
				{/each}
			{/if}
		</svg>
		{#if hover != null && !compact}
			<TimelineReadout
				year={startYear + hover}
				rows={rowsAt(hover).filter((r) => r.value != null)}
				x={x(hover)}
				before={x(hover) > left + plotW / 2}
				{width}
			/>
		{/if}
	{/if}
</div>
{#if compact}
	<TimelineLegend year={startYear + shownYear} rows={rowsAt(shownYear)} bind:focus />
{/if}

<style>
	.plot {
		position: relative;
		width: 100%;
		aspect-ratio: 2.2;
		min-height: 200px;
		font-size: 0.75rem;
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

	.grid.ref {
		opacity: 0.4;
	}

	.tick {
		fill: currentColor;
		opacity: 0.6;
	}

	.line {
		fill: none;
		stroke: var(--series);
		stroke-width: 1.6;
		stroke-linejoin: round;
		stroke-linecap: round;
	}

	.line.entity {
		stroke-width: 2.6;
	}

	.crosshair {
		stroke: currentColor;
		stroke-width: 1;
		opacity: 0.35;
	}

	.dot {
		fill: var(--series);
		stroke: var(--text-bg);
		stroke-width: 2;
	}
</style>
