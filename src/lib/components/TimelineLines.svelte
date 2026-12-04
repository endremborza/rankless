<script lang="ts">
	import type { TimelineSeries } from '$lib/wire/rankless_server/responses';
	import {
		axisLabel,
		drawn,
		firstWithValue,
		fitAxis,
		lineKey,
		linePath
	} from '$lib/utils/timeline-chart';
	import {
		BOTTOM_PX,
		DIM_OPACITY,
		TOP_PX,
		plotLayout,
		seriesColor,
		type EndName,
		type ReadoutRow
	} from '$lib/utils/timeline-layout';
	import TimelinePlot from './TimelinePlot.svelte';

	// A series' first `shown` lines over the years from `lo` (or the first a line has a value) to
	// `hi`, on an axis refitted to them (`fitAxis`: a multiple on a log scale, gridlines on round
	// multiples; a share from 0 to just past its largest), each line in its colour slot, in a
	// `TimelinePlot` that names them at the height of each line's last value and marks a hovered
	// year's value on each.
	export let series: TimelineSeries;
	export let slots: Map<string, number>;
	export let lo: number;
	export let hi: number;
	export let startYear: number;
	export let format: (v: number) => string;
	export let compact: boolean;

	let width = 0;
	let height = 0;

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
	$: layout = plotLayout(
		width,
		tickLabels,
		Math.max(...drawnLines.map((l) => l.name.length)),
		compact,
		from,
		hi
	);
	$: x = layout.x;
	$: plotH = Math.max(0, height - TOP_PX - BOTTOM_PX);
	$: y = (v: number) => TOP_PX + (1 - axis.at(v)) * plotH;
	$: gridlines = axis.ticks.map((t, i) => ({
		y: y(t),
		label: tickLabels[i],
		ref: type === 'multiple' && t === 1
	}));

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
</script>

<TimelinePlot
	bind:width
	bind:height
	aspect
	{layout}
	{startYear}
	label="values by year"
	{gridlines}
	{names}
	{compact}
	{rowsAt}
	let:focus
>
	{#each [...lines].reverse() as l (l.k)}
		<path
			class="line"
			class:entity={l.entity}
			style:opacity={focus != null && focus !== l.k ? DIM_OPACITY : null}
			style:--series={l.color}
			d={l.path}
		/>
	{/each}
	<svelte:fragment slot="hover" let:year>
		{#each lines as l (l.k)}
			{@const v = l.line.values[year]}
			{#if drawn(type, v)}
				<circle class="dot" style:--series={l.color} cx={x(year)} cy={y(v)} r="3.5" />
			{/if}
		{/each}
	</svelte:fragment>
</TimelinePlot>

<style>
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

	.dot {
		fill: var(--series);
		stroke: var(--text-bg);
		stroke-width: 2;
	}
</style>
