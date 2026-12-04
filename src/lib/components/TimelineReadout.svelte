<script lang="ts">
	import { GAP_PX, TOP_PX, type ReadoutRow } from '$lib/utils/timeline-layout';
	import TimelineKey from './TimelineKey.svelte';
	import TimelineYearNote from './TimelineYearNote.svelte';

	// A hovered year's values beside the crosshair at `x`, on the side with more room (`before` puts
	// it left of the crosshair), never past the chart's `width`; `note` follows the year.
	export let year: number;
	export let note: string | undefined = undefined;
	export let rows: ReadoutRow[];
	export let x: number;
	export let before: boolean;
	export let width: number;

	let w = 0;

	$: left = Math.max(0, Math.min(width - w, before ? x - GAP_PX * 2 - w : x + GAP_PX * 2));
</script>

{#if rows.length > 0}
	<div class="readout" bind:offsetWidth={w} style:left="{left}px" style:top="{TOP_PX}px">
		<TimelineYearNote {year} {note} />
		{#each rows as r (r.k)}
			<div class="row" style:--series={r.color}>
				{#if r.rank != null}<span class="rank">{r.rank}.</span>{/if}
				<TimelineKey />
				{#if r.value != null}<strong>{r.value}</strong>{/if}
				<span class="who" class:entity={r.entity}>{r.name}</span>
			</div>
		{/each}
	</div>
{/if}

<style>
	.readout {
		position: absolute;
		pointer-events: none;
		background: var(--text-bg);
		border: 1px solid rgba(var(--color-range-15), 0.25);
		padding: 4px 8px;
		font-size: var(--text-sm);
		white-space: nowrap;
		max-width: 70%;
		overflow: hidden;
		box-shadow: 1px 1px 6px rgba(0, 0, 0, 0.12);
	}

	.row {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.rank {
		min-width: 2.2ch;
		text-align: right;
		opacity: 0.7;
	}

	.who {
		opacity: 0.7;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.who.entity {
		opacity: 1;
	}
</style>
