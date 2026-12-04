<script lang="ts">
	import type { TimelineSeries } from '$lib/wire/rankless_server/responses';
	import { bumpPath, firstWithValue, lineKey, rankTicks } from '$lib/utils/timeline-chart';
	import {
		BOTTOM_PX,
		DIM_OPACITY,
		TEXT_PX,
		TOP_PX,
		MUTED_SERIES,
		plotLayout,
		seriesColor,
		type EndName,
		type ReadoutRow
	} from '$lib/utils/timeline-layout';
	import TimelinePlot from './TimelinePlot.svelte';

	// A series' lines by rank within each year from `lo` (or its first with a rank) to `hi`, 1 on top,
	// each stepping between its `ranks` (`seriesRanks`): among the lines of its kind, a row apiece,
	// or, where the series carries them, among every entity of `cohortOf`, on an axis over the ranks
	// shown, a row at most for each line. The lines a line view draws keep their colours, the rest
	// are muted. In a `TimelinePlot` that names them (a cohort's names after their last ranks) under
	// a caption saying whom they rank among; a readout states the values ranked only where `values`
	// holds.
	export let series: TimelineSeries;
	export let ranks: (number | null)[][];
	export let slots: Map<string, number>;
	export let lo: number;
	export let hi: number;
	export let startYear: number;
	export let format: (v: number) => string;
	export let cohortOf: string;
	export let compact: boolean;
	export let values: boolean;

	const ROW_PX = TEXT_PX * 1.9;
	// The least room between years that still gets a dot per year.
	const DOT_STEP_PX = 12;

	let width = 0;

	$: cohort = series.cohort;
	$: from = firstWithValue(ranks, lo, hi, (r) => r != null);
	$: years = Array.from({ length: hi - from + 1 }, (_, k) => from + k);
	$: shownRanks = ranks.flatMap((r) =>
		years.map((i) => r[i]).filter((v): v is number => v != null)
	);
	$: first = shownRanks.length > 0 ? Math.min(...shownRanks) : 1;
	$: last = shownRanks.length > 0 ? Math.max(...shownRanks) : 1;
	$: most = Math.max(1, ...years.map((i) => ranks.filter((r) => r[i] != null).length));
	$: plotH = Math.min(last - first + 1, most) * ROW_PX;
	$: perRank = plotH / (last - first + 1);
	$: y = (r: number) => TOP_PX + (r - first + 0.5) * perRank;
	$: gridlines = rankTicks(first, last, perRank, ROW_PX * 0.9).map((r) => ({
		y: y(r),
		label: String(r)
	}));
	$: height = TOP_PX + plotH + BOTTOM_PX;
	$: ends = ranks.map((r) => r[hi]);
	$: label = (k: number) => (cohort ? `${ends[k]}. ${series.lines[k].name}` : series.lines[k].name);
	$: layout = plotLayout(
		width,
		[String(last)],
		Math.max(0, ...series.lines.flatMap((_, k) => (ends[k] == null ? [] : [label(k).length]))),
		compact,
		from,
		hi
	);
	$: x = layout.x;
	$: step = layout.plotW / Math.max(hi - from, 1);

	$: lines = series.lines.map((l, k) => {
		const muted = k >= series.shown;
		const shown = years.map((i) => ranks[k][i]);
		return {
			line: l,
			k,
			entity: series.own && k === 0,
			muted,
			color: muted ? MUTED_SERIES : seriesColor(slots.get(lineKey(l)) ?? 0),
			path: bumpPath(
				shown.map((r, j): [number, number] | null => (r == null ? null : [x(from + j), y(r)]))
			),
			dots: shown.flatMap((r, j) => (r == null ? [] : [[x(from + j), y(r)] as const]))
		};
	});
	$: names = lines.flatMap(({ line, k, entity, muted, color }): EndName[] => {
		const end = ends[k];
		return end == null ? [] : [{ k, text: label(k), line, entity, muted, color, y: y(end) }];
	});
	// Muted lines underneath, the entity's on top.
	$: drawOrder = [...lines].sort(
		(a, b) => Number(b.muted) - Number(a.muted) || Number(a.entity) - Number(b.entity) || b.k - a.k
	);

	$: scope = cohort
		? `rank among ${cohort[hi]} ${cohortOf} in ${startYear + hi}`
		: `rank among these ${most} ${cohortOf}`;
	// The lines ranked in year `i`, by rank.
	$: rowsAt = (i: number): ReadoutRow[] =>
		lines
			.flatMap((l) => {
				const r = ranks[l.k][i];
				const v = l.line.values[i];
				return r == null
					? []
					: [
							{
								k: l.k,
								color: l.color,
								name: l.line.name,
								entity: l.entity,
								muted: l.muted,
								rank: r,
								value: values && v != null ? format(v) : undefined
							}
						];
			})
			.sort((a, b) => a.rank - b.rank);
	$: noteAt = (i: number) => (cohort ? `of ${cohort[i]}` : undefined);
</script>

<div class="scope">{scope}</div>
<TimelinePlot
	bind:width
	{height}
	{layout}
	{startYear}
	label="ranks by year"
	{gridlines}
	faint
	{names}
	{compact}
	{rowsAt}
	{noteAt}
	let:focus
>
	{#each drawOrder as l (l.k)}
		<g
			class="line"
			class:entity={l.entity}
			class:muted={l.muted}
			class:focus={focus === l.k}
			style:opacity={focus != null && focus !== l.k ? DIM_OPACITY : null}
			style:--series={l.color}
		>
			<path d={l.path} />
			{#if step >= DOT_STEP_PX && !l.muted}
				{#each l.dots as [cx, cy], j (j)}
					<circle {cx} {cy} r="2.2" />
				{/each}
			{/if}
		</g>
	{/each}
</TimelinePlot>

<style>
	.scope {
		font-size: var(--text-sm);
		opacity: 0.6;
		margin: 2px 0;
	}

	.line path {
		fill: none;
		stroke: var(--series);
		stroke-width: 2;
		stroke-linejoin: round;
		stroke-linecap: round;
	}

	.line circle {
		fill: var(--series);
	}

	.line.entity path {
		stroke-width: 3.2;
	}

	.line.muted.focus path {
		stroke: currentColor;
	}
</style>
