<script lang="ts">
	import { KEY_PX, KEY_STROKE_PX } from '$lib/utils/timeline-layout';

	// A line's colour key beside its name in a readout or a legend, as beside the plot; the colour is
	// the inherited `--series`.
</script>

<span class="key" style:width="{KEY_PX}px" style:border-top-width="{KEY_STROKE_PX}px"></span>

<style>
	.key {
		height: 0;
		border-top-style: solid;
		border-top-color: var(--series);
		flex-shrink: 0;
	}
</style>
