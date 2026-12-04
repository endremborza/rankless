<script lang="ts">
	import type { TimelineSeries } from '$lib/wire/rankless_server/responses';
	import { gutterWidth } from '$lib/utils/cards';
	import { yearLabel } from '$lib/utils/year-ticks';
	import {
		bumpPath,
		firstWithValue,
		hoverYear,
		lineKey,
		plotX,
		rankTicks
	} from '$lib/utils/timeline-chart';
	import {
		BASELINE_PX,
		BOTTOM_PX,
		DIM_OPACITY,
		GAP_PX,
		TEXT_PX,
		TOP_PX,
		MUTED_SERIES,
		YEAR_BASELINE_PX,
		nameRoom,
		seriesColor,
		yearAxis,
		type EndName,
		type ReadoutRow
	} from '$lib/utils/timeline-layout';
	import TimelineLegend from './TimelineLegend.svelte';
	import TimelineNames from './TimelineNames.svelte';
	import TimelineReadout from './TimelineReadout.svelte';

	// A series' lines by rank within each year from `lo` (or its first with a rank) to `hi`, 1 on top,
	// each stepping between its `ranks` (`seriesRanks`): among the lines of its kind, a row apiece,
	// or, where the series carries them, among every entity of `cohortOf`, on an axis over the ranks
	// shown, a row at most for each line. The lines a line view draws keep their colours, the rest
	// are muted. Named beside the plot (`TimelineNames`, a cohort's names after their last ranks),
	// with a readout beside a hovered year; or, when `compact`, in a legend under the plot that reads
	// out the hovered year, an entry tapped bringing its line forward. A readout states the values
	// ranked only where `values` holds.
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
	let hover: number | null = null;
	let focus: number | null = null;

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
	$: ticks = rankTicks(first, last, perRank, ROW_PX * 0.9);
	$: height = TOP_PX + plotH + BOTTOM_PX;
	$: left = gutterWidth([String(last)], TEXT_PX, GAP_PX);
	$: ends = ranks.map((r) => r[hi]);
	$: label = (k: number) => (cohort ? `${ends[k]}. ${series.lines[k].name}` : series.lines[k].name);
	$: room = nameRoom(
		width,
		Math.max(0, ...series.lines.flatMap((_, k) => (ends[k] == null ? [] : [label(k).length])))
	);
	$: plotW = Math.max(0, width - left - (compact ? GAP_PX : room.room));
	$: step = plotW / Math.max(hi - from, 1);
	$: x = plotX(left, plotW, from, hi);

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

	$: yearTicks = yearAxis(from, hi, plotW, startYear);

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
	$: shownYear = hover ?? hi;

	function point(e: PointerEvent) {
		const px = e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
		hover = hoverYear(px, left, plotW, from, hi);
	}
</script>

<div class="scope">{scope}</div>
<div class="plot" bind:clientWidth={width} style:height="{height}px">
	{#if plotW > 0}
		<svg
			{width}
			{height}
			role="img"
			aria-label="ranks by year"
			on:pointermove={point}
			on:pointerdown={point}
			on:pointerleave={() => (hover = null)}
		>
			{#each ticks as r (r)}
				<line class="grid" x1={left} x2={left + plotW} y1={y(r)} y2={y(r)} />
				<text class="tick" x={left - GAP_PX} y={y(r) + BASELINE_PX} text-anchor="end">{r}</text>
			{/each}
			{#each yearTicks.years as i (i)}
				<text class="tick" x={x(i)} y={height - YEAR_BASELINE_PX} text-anchor="middle"
					>{yearLabel(startYear + i, yearTicks.step)}</text
				>
			{/each}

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
			{/if}
		</svg>
		{#if hover != null && !compact}
			<TimelineReadout
				year={startYear + hover}
				note={cohort ? `of ${cohort[hover]}` : undefined}
				rows={rowsAt(hover)}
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
		note={cohort ? `of ${cohort[shownYear]}` : undefined}
		rows={rowsAt(shownYear)}
		bind:focus
	/>
{/if}

<style>
	.scope {
		font-size: var(--text-sm);
		opacity: 0.6;
		margin: 2px 0;
	}

	.plot {
		position: relative;
		width: 100%;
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
		opacity: 0.06;
	}

	.tick {
		fill: currentColor;
		opacity: 0.6;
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

	.crosshair {
		stroke: currentColor;
		stroke-width: 1;
		opacity: 0.35;
	}
</style>
