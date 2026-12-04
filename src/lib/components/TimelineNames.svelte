<svelte:options namespace="svg" />

<script lang="ts">
	import type * as tt from '$lib/tree-types';
	import { entToLink } from '$lib/tree-functions';
	import { CHAR_W, clipToWidth } from '$lib/utils/cards';
	import { spreadLabels } from '$lib/utils/timeline-chart';
	import {
		BASELINE_PX,
		DIM_OPACITY,
		GAP_PX,
		KEY_PX,
		KEY_STROKE_PX,
		LABEL_GAP_PX,
		TEXT_PX,
		type EndName
	} from '$lib/utils/timeline-layout';

	// The names of a timeline view's lines beside the plot, past its right edge `edge`: each moved
	// apart from the others between `top` and `bottom` as little as it can be, after a key in its
	// line's colour. A comparison's name links to its page; pointing at a name brings its line
	// forward (`focus`).
	export let names: EndName[];
	export let edge: number;
	export let top: number;
	export let bottom: number;
	export let width: number;
	export let focus: number | null;

	$: ys = spreadLabels(
		names.map((n) => n.y),
		top,
		bottom,
		LABEL_GAP_PX
	);
	$: key = edge + GAP_PX;
</script>

{#each names as n, i (n.k)}
	<g
		class="end"
		class:entity={n.entity}
		class:muted={n.muted}
		class:focus={focus === n.k}
		style:opacity={focus != null && focus !== n.k ? DIM_OPACITY : null}
		style:--series={n.color}
		role="presentation"
		on:pointerenter={() => (focus = n.k)}
		on:pointerleave={() => (focus = null)}
	>
		<line
			class="key"
			x1={key}
			x2={key + KEY_PX}
			y1={ys[i]}
			y2={ys[i]}
			stroke-width={KEY_STROKE_PX}
		/>
		{#if n.entity}
			<text class="name" x={key + KEY_PX + GAP_PX} y={ys[i] + BASELINE_PX}
				>{clipToWidth(n.text, width, TEXT_PX, CHAR_W.mono)}</text
			>
		{:else}
			<a href={entToLink({ ...n.line, rootType: n.line.rootType as tt.RootType })}>
				<text class="name" x={key + KEY_PX + GAP_PX} y={ys[i] + BASELINE_PX}
					>{clipToWidth(n.text, width, TEXT_PX, CHAR_W.mono)}</text
				>
			</a>
		{/if}
	</g>
{/each}

<style>
	/* The names move with the lines they name, at once. */
	.end {
		transition: none;
	}

	.key {
		stroke: var(--series);
		stroke-linecap: round;
	}

	.muted.focus .key {
		stroke: currentColor;
	}

	.name {
		fill: currentColor;
		opacity: 0.8;
	}

	.entity .name {
		font-weight: 700;
		opacity: 1;
	}

	a:hover .name {
		text-decoration: underline;
		opacity: 1;
	}
</style>
