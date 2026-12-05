<script lang="ts">
	import { semantify, semOptioned } from '$lib/text-format-util';
	import type { LevelOutSpec, OMap, RootType } from '$lib/tree-types';
	import { fade } from 'svelte/transition';
	import Picker from './Picker.svelte';

	export let levelSpec: LevelOutSpec;
	export let index: number;
	export let selectedBreakdowns: string[];
	export let totalD1Offset: number;
	export let d2OffsetCenter: number;
	export let rootType: RootType;
	export let allowControls: boolean = true;
	export let dBasedStyle: (d1: OMap<number>, d2: OMap<number>, d3: OMap<number>) => string;

	$: canSelect = levelSpec.levelOptions.length > 1 && allowControls;
	// Only a shown level has a breakdown to name.
	$: sentence = levelSpec.isVisible
		? semantify(selectedBreakdowns[index], rootType, selectedBreakdowns, index).split('<')[0]
		: '';
</script>

{#if levelSpec.isVisible}
	<div
		transition:fade={{ duration: 400 }}
		class="sentenceline"
		style={dBasedStyle(
			{
				top: levelSpec.topOffset + levelSpec.totalSize * 0.2 + totalD1Offset,
				height: levelSpec.totalSize * 0.25
			},
			{},
			{}
		)}
	>
		<div class="sel-cover" style="--d2-shift: {d2OffsetCenter}%">
			{#if canSelect}
				<Picker
					bind:value={selectedBreakdowns[index]}
					label="Breakdown selection"
					face={sentence}
					options={levelSpec.levelOptions.map(
						(bd) =>
							[bd, semOptioned(semantify(bd, rootType, selectedBreakdowns, index), bd)] as const
					)}
				/>
			{:else}
				<span>{sentence}</span>
			{/if}
		</div>
		<div class="bg filler"></div>
	</div>
{/if}

<style>
	span {
		text-align: center;
	}

	.sentenceline {
		position: absolute;
		transition: all 700ms;
		display: flex;
		justify-content: left;
		align-items: center;
		left: 0%;
		width: 100%;
		backdrop-filter: blur(5px);
		-webkit-backdrop-filter: blur(5px);
		box-shadow: 0 0 4px 4px #ffffff80;
	}

	.filler {
		position: absolute;
		left: 0px;
		width: 100%;
		height: 100%;
	}

	.bg {
		z-index: -1;
	}

	.sel-cover {
		display: flex;
		justify-content: center;
		align-items: center;
		margin-left: var(--d2-shift);
		transform: translateX(-50%);
		--picker-bg: #ffffff70;
		/* The face sits on a light veil in either scheme. */
		--color-control: var(--color-theme-darkblue);
	}

	.sel-cover > :global(*) {
		backdrop-filter: blur(10px);
		-webkit-backdrop-filter: blur(10px);
	}

	.sel-cover > span {
		padding: 8px;
		background: var(--picker-bg);
	}
</style>
