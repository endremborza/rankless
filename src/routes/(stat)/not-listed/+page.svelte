<script lang="ts">
	import { onMount } from 'svelte';
	import EmailPreferences from '$lib/components/EmailPreferences.svelte';
	import { METHODOLOGY } from '$lib/wire/rankless_server/responses';
	import { NOT_LISTED_QUESTION, notListedAnswer, pluralize } from '$lib/text-format-util';
	import { purposesFor } from '$lib/types/email-consent';
	import { UNKNOWN_PAIRING, type OpenAlexPairing } from '$lib/types/not-listed';
	import type { PageData } from './$types';

	export let data: PageData;

	let pairing: OpenAlexPairing | null = null;

	onMount(async () => {
		pairing = await fetch('/api/openalex-pairing')
			.then((r) => (r.ok ? r.json() : UNKNOWN_PAIRING))
			.catch(() => UNKNOWN_PAIRING);
	});
</script>

<svelte:head>
	<title>Not on Rankless yet — Rankless</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<section>
	<h1>You are not on Rankless yet</h1>
	<p class="pairing" aria-live="polite">
		{#if pairing === null}
			Checking OpenAlex for your ORCID iD…
		{:else if pairing.status === 'paired'}
			OpenAlex pairs your ORCID iD with
			<a href={pairing.id} target="_blank">{pairing.name || pairing.id}</a>
			({pluralize('work', pairing.works)}, {pluralize('citation', pairing.citations)}), which is how
			we find you.
		{:else if pairing.status === 'unpaired'}
			OpenAlex pairs no author record with your ORCID iD yet, so we cannot find you: the first point
			below says how to fix that.
		{:else}
			We could not reach OpenAlex just now to check whether it pairs your ORCID iD with your record:
			the first point below says how to check.
		{/if}
	</p>
	<h2>{NOT_LISTED_QUESTION}</h2>
	<div class="answer">{@html notListedAnswer(METHODOLOGY.workScreen)}</div>
	<EmailPreferences keys={purposesFor(false, true)} />
	<p class="continue"><a href={data.continueTo}>Continue to Rankless</a></p>
</section>

<style>
	section {
		max-width: 640px;
		margin: 0 auto;
		padding: 56px var(--unified-margin, 16px);
	}

	h1 {
		font-size: 2.2rem;
		margin: 0 0 12px 0;
		letter-spacing: -0.01em;
	}

	h2 {
		font-size: 1.3rem;
		margin: 24px 0 8px 0;
	}

	.pairing {
		min-height: 3em;
	}

	.continue {
		margin-top: 24px;
	}
</style>
