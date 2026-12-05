<script lang="ts">
	import {
		METHODOLOGY,
		type TimelineResp,
		type TimelineSeries
	} from '$lib/wire/rankless_server/responses';
	import type { TimelineGroup, TimelineView } from '$lib/wire/rankless_rs/timeline';
	import type * as tt from '$lib/tree-types';
	import { formatValue } from '$lib/table-utils';
	import { prettifyRoot } from '$lib/text-format-util';
	import { TIMELINE, TIMELINE_PEERS_ID } from '$lib/wire/rankless_rs/timeline';
	import {
		firstDrawn,
		inView,
		lineSlots,
		rankHeights,
		rankWindow,
		rankYears,
		seriesGroups,
		seriesRanks,
		valueHeights,
		zoomedYears,
		MIN_ZOOM_YEARS
	} from '$lib/utils/timeline-chart';
	import { LABEL_SHARE, isCompact } from '$lib/utils/timeline-layout';
	import Picker from './Picker.svelte';
	import ViewToggle from './ViewToggle.svelte';
	import YearRangeBrush from './YearRangeBrush.svelte';
	import TimelineLines from './TimelineLines.svelte';
	import TimelineRanks from './TimelineRanks.svelte';

	// A timeline root's series over the years, one at a time, in one of two views: as lines, the
	// entity's beside the nearest it is compared with (or a country's largest fields), or as ranks
	// within each year, among those lines or among every entity of its kind. The toggle picks the
	// view and the title the series among those the view offers. The series picked stays the
	// reader's across views: a view that does not offer it shows its counterpart there (`inView`),
	// and a switch back shows it again. A series without a line view states no values. The brush
	// below spans the years from the first the view draws anything in (`firstDrawn`), drawing the
	// series' first line (its ranks in a rank view). Each view keeps the zoom the brush last set on
	// it (`zoomedYears`: narrowed to what fits, a rank view's within `rankYears`, dropped where it
	// ends too soon after the series' first year); until then, and once reset, it shows its default
	// years at any width: lines from `TIMELINE.openYear`, ranks the latest that fit. A narrow chart
	// names its lines in a legend under the plot (`isCompact`).
	export let timeline: TimelineResp;

	const texts = new Map(METHODOLOGY.texts.map((t) => [t.id, t]));
	const peersText = texts.get(TIMELINE_PEERS_ID);
	const VIEWS: [TimelineView, string][] = [
		['lines', 'lines'],
		['ranks', 'ranks']
	];
	const GROUP_LABELS: Record<TimelineGroup, string> = {
		efficiency: 'Impact',
		volume: 'Shares',
		fields: 'Fields'
	};
	// A rank view ranks a share of the world's as what it counts (`rankId`).
	const RANK_GROUP_LABELS: Record<TimelineGroup, string> = { ...GROUP_LABELS, volume: 'Volume' };

	let picked: string;
	let view: TimelineView;
	let zooms: Partial<Record<TimelineView, [number, number]>> = {};
	let width = 0;

	$: reset(timeline);
	$: series = inView(timeline.series, picked, view);
	$: n = timeline.series[0].lines[0].values.length;
	$: viewOptions = VIEWS.filter(([v]) => timeline.series.some((s) => s.views.includes(v)));
	$: type = series.value.type;
	$: textOf = (s: TimelineSeries) => texts.get(view === 'ranks' ? s.rankId : s.id);
	$: about = textOf(series);
	$: groupLabels = view === 'ranks' ? RANK_GROUP_LABELS : GROUP_LABELS;
	$: menu = seriesGroups(timeline.series.filter((s) => s.views.includes(view))).map(
		([g, ss]) => [groupLabels[g], ss.map((s) => [s.id, textOf(s)?.label ?? s.id] as const)] as const
	);
	$: compact = isCompact(width);
	// A line keeps its colour across the series that show the entity, and the fields across theirs.
	$: slots = lineSlots(timeline.series.filter((s) => s.own === series.own));
	$: rootType = series.lines[0].rootType as tt.RootType;
	$: cohortOf =
		series.rankScope === 'country'
			? `${prettifyRoot(rootType)} in ${timeline.country}`
			: prettifyRoot(rootType);
	// A rank view's plot width before it is drawn: the real one follows from the years it opens on,
	// which follow from this.
	$: rankPlotW = width * (1 - LABEL_SHARE);
	$: maxSpan = view === 'ranks' ? rankYears(rankPlotW) - 1 : n - 1;
	$: ranks = view === 'ranks' ? seriesRanks(series) : null;
	$: first = firstDrawn(series, ranks, 0, n - 1);
	$: opensAt = Math.min(Math.max(first, TIMELINE.openYear - timeline.startYear), n - 1);
	$: home = ranks ? rankWindow(n, rankPlotW, first) : ([opensAt, n - 1] as [number, number]);
	$: zoom = zooms[view];
	$: zoomed = zoom && zoomedYears(zoom, maxSpan, first);
	$: range = zoomed ?? home;
	$: [lo, hi] = range;
	$: format = (v: number) => formatValue(type, v);
	$: overview = ranks ? rankHeights(ranks[0]) : valueHeights(type, series.lines[0].values);

	function reset(t: TimelineResp) {
		picked = t.series[0].id;
		view = t.series[0].views[0];
		zooms = {};
	}
</script>

<header class="head">
	<h2>
		{#if timeline.series.length > 1}
			<Picker
				groups={menu}
				bind:value={() => series.id, (id) => (picked = id)}
				label="What the timeline shows"
			/>
		{:else}
			{about?.label ?? series.id}
		{/if}
	</h2>
	{#if viewOptions.length > 1}
		<ViewToggle options={viewOptions} bind:value={view} />
	{/if}
</header>

<div class="chart" bind:clientWidth={width}>
	<!-- Each series' view starts afresh: the line brought forward is an index into its lines. -->
	{#key series.id}
		{#if ranks}
			<TimelineRanks
				{series}
				{ranks}
				{slots}
				{lo}
				{hi}
				startYear={timeline.startYear}
				{format}
				{cohortOf}
				{compact}
				showValues={series.views.includes('lines')}
			/>
		{:else}
			<TimelineLines {series} {slots} {lo} {hi} startYear={timeline.startYear} {format} {compact} />
		{/if}
	{/key}
</div>

{#if n - first > MIN_ZOOM_YEARS}
	<div class="zoom">
		<YearRangeBrush
			heights={overview.slice(first)}
			startYear={timeline.startYear + first}
			{maxSpan}
			range={[lo - first, hi - first]}
			mark={([a, b]) => (zooms = { ...zooms, [view]: [a + first, b + first] })}
		/>
		<div class="zoom-note">
			<span>{timeline.startYear + lo}–{timeline.startYear + hi}</span>
			{#if zoomed}
				<button class="reset" on:click={() => (zooms = { ...zooms, [view]: undefined })}
					>{view === 'ranks' ? 'latest years' : `from ${timeline.startYear + home[0]}`}</button
				>
			{:else}
				<span>drag to zoom</span>
			{/if}
		</div>
	</div>
{/if}

{#if about}
	<details class="about">
		<summary>How this is measured</summary>
		<p>{about.meaning}</p>
		{#if about.rationale}<p>{about.rationale}</p>{/if}
		{#if peersText && series.own}<p>{peersText.meaning}</p>{/if}
	</details>
{/if}

<style>
	.head h2 {
		flex: 1 1 16em;
		min-width: 0;
		margin: 0;
		font-size: var(--text-md);
		text-align: left;
	}

	.head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 8px;
		margin-bottom: 6px;
	}

	.zoom {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin-top: 4px;
	}

	.zoom-note {
		display: flex;
		justify-content: space-between;
		font-size: var(--text-sm);
		opacity: 0.7;
	}

	.reset {
		background: none;
		border: none;
		padding: 0;
		font: inherit;
		color: inherit;
		text-decoration: underline;
		cursor: pointer;
	}

	.about {
		font-size: var(--text-sm);
		opacity: 0.8;
	}

	.about summary {
		cursor: pointer;
		padding: 4px 0;
	}

	.about p {
		margin-top: 4px;
		line-height: 1.4;
	}
</style>
