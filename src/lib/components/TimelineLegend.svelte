<script lang="ts">
	import type { ReadoutRow } from '$lib/utils/timeline-layout';
	import TimelineKey from './TimelineKey.svelte';
	import TimelineYearNote from './TimelineYearNote.svelte';

	// A narrow chart's key and readout in one, under the plot: each line's colour, rank, name and
	// value in `year` (the hovered year, else the last shown), `note` after the year. Tapping an entry
	// brings its line forward (`focus`), tapping it again lets go.
	export let year: number;
	export let note: string | undefined = undefined;
	export let rows: ReadoutRow[];
	export let focus: number | null;
</script>

<div class="legend">
	<TimelineYearNote {year} {note} />
	<ul>
		{#each rows as r (r.k)}
			<li class:dim={focus != null && focus !== r.k}>
				<button
					class:entity={r.entity}
					class:muted={r.muted}
					style:--series={r.muted && focus === r.k ? 'currentColor' : r.color}
					aria-pressed={focus === r.k}
					on:click={() => (focus = focus === r.k ? null : r.k)}
				>
					<TimelineKey />
					{#if r.rank != null}<span class="rank">{r.rank}.</span>{/if}
					<span class="name">{r.name}</span>
					{#if r.value != null}<span class="value">{r.value}</span>{/if}
				</button>
			</li>
		{/each}
	</ul>
</div>

<style>
	.legend {
		font-size: var(--text-sm);
		margin-top: 4px;
	}

	ul {
		list-style: none;
		margin: 0;
		padding: 0;
	}

	li.dim {
		opacity: 0.35;
	}

	button {
		display: flex;
		align-items: center;
		gap: 6px;
		width: 100%;
		padding: 3px 0;
		background: none;
		border: none;
		font: inherit;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}

	.rank {
		min-width: 3.5ch;
		text-align: right;
		opacity: 0.7;
	}

	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		opacity: 0.85;
	}

	.entity .name {
		font-weight: 700;
		opacity: 1;
	}

	.muted .name {
		opacity: 0.6;
	}

	.value {
		margin-left: auto;
		padding-left: 8px;
		font-variant-numeric: tabular-nums;
	}
</style>
