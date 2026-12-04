<script lang="ts" generics="T extends string | number">
	// A choice among options, made in the platform's own menu (the native sheet on a phone). Its face
	// shows the chosen option (or `face`) framed in the theme's control colour with a down arrow, so
	// it reads as something to open, and the menu lies unseen over the face, so a tap anywhere on it
	// opens the menu. The face takes the size of the text around it, its text set between the
	// capitals' top and the baseline so it sits centred whatever its letters; where it wraps, its
	// lines are balanced and centred and the arrow stays with the last word. `groups` heads sections of
	// options; `--picker-bg` fills the face where it sits over a drawing.
	type Options = readonly (readonly [T, string])[];

	export let value: T;
	export let label: string;
	export let options: Options = [];
	export let groups: readonly (readonly [string, Options])[] = [];
	export let face: string | undefined = undefined;

	$: chosen =
		face ?? [...options, ...groups.flatMap(([, o]) => o)].find(([v]) => v === value)?.[1] ?? '';
	$: cut = chosen.lastIndexOf(' ') + 1;
</script>

<span class="picker">
	<span class="face" aria-hidden="true"
		>{chosen.slice(0, cut)}<span class="last">{chosen.slice(cut)}<span class="arrow">▾</span></span
		></span
	>
	<select bind:value aria-label={label}>
		{#each options as [v, text], i (i)}
			<option value={v}>{text}</option>
		{/each}
		{#each groups as [heading, opts], i (i)}
			<optgroup label={heading}>
				{#each opts as [v, text], j (j)}
					<option value={v}>{text}</option>
				{/each}
			</optgroup>
		{/each}
	</select>
</span>

<style>
	.picker {
		position: relative;
		display: inline-block;
		max-width: 100%;
	}

	.face {
		display: inline-block;
		box-sizing: border-box;
		max-width: 100%;
		padding: 0.5em;
		border: 1px solid var(--color-theme-darkblue);
		line-height: 1.3;
		text-box: trim-both cap alphabetic;
		text-align: center;
		text-wrap: balance;
		color: var(--color-theme-darkblue);
		background: var(--picker-bg, transparent);
		transition: background 0.15s;
	}

	.last {
		white-space: nowrap;
	}

	.arrow {
		margin-left: 0.35em;
		font-size: 0.75em;
	}

	.picker:hover .face {
		background: rgba(var(--color-range-15), 0.1);
	}

	.picker:has(select:focus-visible) .face {
		outline: 2px solid rgb(var(--color-range-15));
		outline-offset: 2px;
	}

	/* At this size a phone does not zoom in on the focused menu. */
	select {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		opacity: 0;
		font-size: 16px;
		cursor: pointer;
		appearance: menulist-button;
	}
</style>
