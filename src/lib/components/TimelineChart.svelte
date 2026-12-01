<script lang="ts">
	import { METHODOLOGY, type TimelineResp } from '$lib/wire/rankless_server/responses';
	import type * as tt from '$lib/tree-types';
	import { FONT_SIZE_PX } from '$lib/constants';
	import { formatValue } from '$lib/table-utils';
	import { entToLink } from '$lib/tree-functions';
	import { CHAR_W, clipToWidth, gutterWidth } from '$lib/utils/cards';
	import { spacedYearStep, yearLabel } from '$lib/utils/year-ticks';
	import { TIMELINE_PEERS_ID } from '$lib/wire/rankless_rs/timeline';
	import {
		axisLabel,
		drawn,
		fitAxis,
		lineKey,
		linePath,
		lineSlots,
		spreadLabels,
		MIN_ZOOM_YEARS
	} from '$lib/utils/timeline-chart';
	import ViewToggle from './ViewToggle.svelte';
	import YearRangeBrush from './YearRangeBrush.svelte';

	// A timeline root's metrics over the years: the entity's line beside the ones it is compared
	// with, one metric at a time. The brush below narrows the years shown and the axis refits to them.
	export let timeline: TimelineResp;

	const TEXT_PX = FONT_SIZE_PX * 0.75;
	// The monospace glyph advance, what label widths are estimated from.
	const CHAR_PX = TEXT_PX * CHAR_W.mono;
	const KEY_PX = 14;
	const GAP_PX = 6;
	const TOP_PX = TEXT_PX;
	const BOTTOM_PX = TEXT_PX * 2;
	// The most of the width the end labels take.
	const LABEL_SHARE = 0.34;
	const texts = new Map(METHODOLOGY.texts.map((t) => [t.id, t]));
	const peersText = texts.get(TIMELINE_PEERS_ID);

	let metricId = '';
	let range: [number, number] = [0, 0];
	let hover: number | null = null;
	let width = 0;
	let height = 0;
	let readoutW = 0;

	$: reset(timeline);
	$: n = timeline.metrics[0].lines[0].values.length;
	$: metric = timeline.metrics.find((m) => m.id === metricId) ?? timeline.metrics[0];
	$: type = metric.value.type;
	$: about = texts.get(metric.id);
	$: slots = lineSlots(timeline.metrics);
	$: [lo, hi] = range;
	$: zoomed = lo > 0 || hi < n - 1;
	$: format = (v: number) => formatValue(type, v);

	$: axis = fitAxis(
		type,
		metric.lines.flatMap((l) =>
			l.values.slice(lo, hi + 1).filter((v): v is number => drawn(type, v))
		)
	);
	$: tickLabels = axis.ticks.map((t) => axisLabel(type, t));
	$: left = gutterWidth(tickLabels, TEXT_PX, GAP_PX);
	$: labelChars = Math.max(...metric.lines.map((l) => l.name.length));
	$: labelW = Math.min(width * LABEL_SHARE, KEY_PX + GAP_PX + labelChars * CHAR_PX);
	$: plotW = Math.max(0, width - left - labelW - GAP_PX);
	$: plotH = Math.max(0, height - TOP_PX - BOTTOM_PX);
	$: x = (i: number) => left + (hi > lo ? ((i - lo) / (hi - lo)) * plotW : plotW / 2);
	$: y = (v: number) => TOP_PX + (1 - axis.at(v)) * plotH;

	$: lines = metric.lines.map((l, i) => {
		const shown = l.values.slice(lo, hi + 1);
		const last = shown.findLastIndex((v) => drawn(type, v));
		return {
			line: l,
			entity: i === 0,
			slot: slots.get(lineKey(l)) ?? 0,
			path: linePath(shown.map((v, k) => (drawn(type, v) ? [x(lo + k), y(v)] : null))),
			endY: last < 0 ? null : y(shown[last]!)
		};
	});
	$: ended = lines.filter((l) => l.endY != null);
	$: labelYs = spreadLabels(
		ended.map((l) => l.endY!),
		TOP_PX,
		TOP_PX + plotH,
		TEXT_PX * 1.25
	);
	$: nameW = labelW - KEY_PX - GAP_PX;

	$: yearStep = spacedYearStep(plotW / Math.max(hi - lo, 1), CHAR_PX, timeline.startYear);
	$: yearTicks = Array.from({ length: hi - lo + 1 }, (_, k) => lo + k).filter(
		(i) => (timeline.startYear + i) % yearStep === 0
	);

	$: readout =
		hover == null
			? []
			: lines
					.flatMap((l) => {
						const v = l.line.values[hover!];
						return drawn(type, v) ? [{ ...l, v }] : [];
					})
					.sort((a, b) => b.v - a.v);
	// Beside the crosshair, on the side with more room, never past the chart's edges.
	$: readoutX =
		hover == null
			? 0
			: Math.max(
					0,
					Math.min(
						width - readoutW,
						x(hover) > left + plotW / 2 ? x(hover) - GAP_PX * 2 - readoutW : x(hover) + GAP_PX * 2
					)
				);

	function reset(t: TimelineResp) {
		metricId = t.metrics[0].id;
		range = [0, t.metrics[0].lines[0].values.length - 1];
		hover = null;
	}

	function point(e: PointerEvent) {
		const px = e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
		const k = Math.round(((px - left) / Math.max(plotW, 1)) * (hi - lo));
		hover = px < left || px > left + plotW ? null : lo + Math.min(Math.max(k, 0), hi - lo);
	}
</script>

<header class="head">
	<h2>{about?.label ?? metric.id}</h2>
	{#if timeline.metrics.length > 1}
		<ViewToggle
			options={timeline.metrics.map((m) => {
				const t = texts.get(m.id);
				return [m.id, t?.header ?? t?.label ?? m.id] as const;
			})}
			bind:value={metricId}
		/>
	{/if}
</header>

<div class="plot" bind:clientWidth={width} bind:clientHeight={height}>
	{#if plotW > 0 && plotH > 0}
		<svg
			{width}
			{height}
			role="img"
			aria-label={about?.label}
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
				<text class="tick" x={left - GAP_PX} y={y(t) + TEXT_PX * 0.35} text-anchor="end"
					>{tickLabels[i]}</text
				>
			{/each}
			{#each yearTicks as i (i)}
				<text class="tick" x={x(i)} y={height - TEXT_PX * 0.4} text-anchor="middle"
					>{yearLabel(timeline.startYear + i, yearStep)}</text
				>
			{/each}

			{#each [...lines].reverse() as l, i (i)}
				<path class="line slot-{l.slot}" class:entity={l.entity} d={l.path} />
			{/each}

			{#each ended as l, i (i)}
				<g class="end slot-{l.slot}" transform="translate({left + plotW + GAP_PX}, {labelYs[i]})">
					<line class="key" x1="0" x2={KEY_PX} y1="0" y2="0" />
					{#if l.entity}
						<text class="name entity" x={KEY_PX + GAP_PX} y={TEXT_PX * 0.35}
							>{clipToWidth(l.line.name, nameW, TEXT_PX, CHAR_W.mono)}</text
						>
					{:else}
						<a href={entToLink({ ...l.line, rootType: l.line.rootType as tt.RootType })}>
							<text class="name" x={KEY_PX + GAP_PX} y={TEXT_PX * 0.35}
								>{clipToWidth(l.line.name, nameW, TEXT_PX, CHAR_W.mono)}</text
							>
						</a>
					{/if}
				</g>
			{/each}

			{#if hover != null}
				<line class="crosshair" x1={x(hover)} x2={x(hover)} y1={TOP_PX} y2={TOP_PX + plotH} />
				{#each readout as r, i (i)}
					<circle class="dot slot-{r.slot}" cx={x(hover)} cy={y(r.v)} r="3.5" />
				{/each}
			{/if}
		</svg>
		{#if hover != null && readout.length > 0}
			<div
				class="readout"
				bind:offsetWidth={readoutW}
				style:left="{readoutX}px"
				style:top="{TOP_PX}px"
			>
				<div class="year">{timeline.startYear + hover}</div>
				{#each readout as r, i (i)}
					<div class="row slot-{r.slot}">
						<span class="key"></span>
						<strong>{format(r.v)}</strong>
						<span class="who" class:entity={r.entity}>{r.line.name}</span>
					</div>
				{/each}
			</div>
		{/if}
	{/if}
</div>

{#if n > MIN_ZOOM_YEARS}
	<div class="zoom">
		<YearRangeBrush
			values={metric.lines[0].values}
			{type}
			startYear={timeline.startYear}
			bind:range
		/>
		<div class="zoom-note">
			<span>{timeline.startYear + lo}–{timeline.startYear + hi}</span>
			{#if zoomed}
				<button class="reset" on:click={() => (range = [0, n - 1])}>all years</button>
			{:else}
				<span class="hint">drag to zoom</span>
			{/if}
		</div>
	</div>
{/if}

{#if about}
	<details class="about">
		<summary>How this is measured</summary>
		<p>{about.meaning}</p>
		{#if about.rationale}<p>{about.rationale}</p>{/if}
		{#if peersText}<p>{peersText.meaning}</p>{/if}
	</details>
{/if}

<style>
	/* The labels move with the lines they name, at once. */
	.end {
		transition: none;
	}

	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 8px;
	}

	.head h2 {
		text-align: left;
		margin: 0;
	}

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

	/* Identity also rides the end labels. */
	.slot-0 {
		--series: var(--color-series-0);
	}
	.slot-1 {
		--series: var(--color-series-1);
	}
	.slot-2 {
		--series: var(--color-series-2);
	}
	.slot-3 {
		--series: var(--color-series-3);
	}
	.slot-4 {
		--series: var(--color-series-4);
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

	.end .key {
		stroke: var(--series);
		stroke-width: 2.6;
		stroke-linecap: round;
	}

	.name {
		fill: currentColor;
		opacity: 0.8;
	}

	.name.entity {
		font-weight: 700;
		opacity: 1;
	}

	a:hover .name {
		text-decoration: underline;
		opacity: 1;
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

	.readout {
		position: absolute;
		pointer-events: none;
		background: var(--text-bg);
		border: 1px solid rgba(var(--color-range-15), 0.25);
		border-radius: 4px;
		padding: 4px 8px;
		font-size: var(--text-sm);
		white-space: nowrap;
		max-width: 70%;
		overflow: hidden;
		box-shadow: 1px 1px 6px rgba(0, 0, 0, 0.12);
	}

	.readout .year {
		font-weight: 700;
		margin-bottom: 2px;
	}

	.readout .row {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.readout .key {
		width: 12px;
		height: 0;
		border-top: 2.6px solid var(--series);
		flex-shrink: 0;
	}

	.readout .who {
		opacity: 0.7;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.readout .who.entity {
		opacity: 1;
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
