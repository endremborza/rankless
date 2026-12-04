<script lang="ts">
	// The year a readout or a legend lists, `note` after it.
	export let year: number;
	export let note: string | undefined;
</script>

<div class="year">
	{year}{#if note}<span class="note">{note}</span>{/if}
</div>

<style>
	.year {
		font-weight: 700;
		margin-bottom: 2px;
	}

	.note {
		margin-left: 0.6ch;
		font-weight: 400;
		opacity: 0.7;
	}
</style>
