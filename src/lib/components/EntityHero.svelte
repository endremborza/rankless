<script lang="ts">
	import {
		METHODOLOGY,
		type EntityPeersResp,
		type LadderResp,
		type TimelineResp,
		type ViewResult
	} from '$lib/wire/rankless_server/responses';
	import type * as tt from '$lib/tree-types';
	import { pluralize, formatNumber, shownCitations } from '$lib/text-format-util';
	import {
		HERO_CONFIG,
		buildLeaderRows,
		buildImpactTiles,
		buildProductionTiles
	} from '$lib/hero-config';
	import { STANDING_MIN_TIER } from '$lib/peers-utils';
	import YearTicks from '$lib/components/YearTicks.svelte';
	import TimelineChart from '$lib/components/TimelineChart.svelte';
	import IndexedCitationLink from '$lib/components/IndexedCitationLink.svelte';
	import HeroFieldBlocks from '$lib/components/HeroFieldBlocks.svelte';

	export let view: ViewResult;
	export let rootType: tt.RootType;
	export let semanticId: string;
	export let peersData: EntityPeersResp | null = null;
	export let ladder: LadderResp | null = null;
	// A timeline root's years, shown in place of the last decade's counts.
	export let timeline: TimelineResp | null = null;
	export let citeText = '';
	export let hitPaperCount = 0;
	export let abstract: string | null = null;
	export let abstractLoading = false;

	const MAX_CHIPS = 5;
	const MAX_TOPICS = 8;

	let abstractExpanded = false;
	let ticksHeight: number;
	let ticksWidth: number;

	$: cfg = HERO_CONFIG[rootType];
	$: isHitPaper = rootType === 'hit-papers';
	$: citations = shownCitations(view);
	$: hIndex = peersData?.hero.hIndex ?? null;
	$: doi = isHitPaper && !semanticId.startsWith('W') ? semanticId : null;

	// Relations arrive already grouped by relation type, keyed by name (paper-topics, …).
	$: grouped = view.relations;

	$: leaderRows = buildLeaderRows(grouped, cfg.leaders);
	// On a subfield page the entity is itself a subfield, so it can surface among its own field tiles
	// (e.g. via one of its top topics) — strip it so the tiles show only sibling fields, never self.
	$: selfSemanticId = rootType === 'subfields' ? semanticId : null;
	$: impactTiles = buildImpactTiles(
		cfg,
		peersData,
		ladder,
		grouped,
		rootType,
		MAX_CHIPS,
		STANDING_MIN_TIER,
		MAX_TOPICS,
		selfSemanticId
	);
	// Papers-per-subfield (semantic id → count) from the peers profile, so a field tile a top topic
	// pulls in beyond the top paper-fields still shows its count.
	$: refPapers = new Map((peersData?.refSubfields ?? []).map((s) => [s.semanticId, s.papers]));
	$: productionTiles = buildProductionTiles(
		grouped,
		refPapers,
		MAX_CHIPS,
		MAX_TOPICS,
		selfSemanticId,
		!isHitPaper
	);
</script>

<div class="hero">
	<div class="hero-top">
		<h1>{@html view.name}</h1>
		<div class="stat">
			{#if cfg.statVariant === 'paper'}
				<div class="stat-big">{citeText}</div>
				<div class="stat-sub">published {view.startYear}</div>
			{:else}
				<div class="stat-big">{pluralize('citation', citations)}</div>
				<div class="stat-sub">
					{pluralize('paper', view.papers)} ·
					{#if citations !== view.citations}{formatNumber(view.citations)}{/if}
					<IndexedCitationLink />
					{#if cfg.showHitPapers && hitPaperCount > 0}
						· <a href="#papers">{pluralize('hit paper', hitPaperCount)}</a>
					{/if}
					{#if cfg.showHIndex && hIndex != null}
						· h-index {hIndex}
					{/if}
					{#if cfg.sinceNote === 'complete'}
						· since {METHODOLOGY.workScreen.firstYear}
					{:else if cfg.sinceNote === 'startYear'}
						· active since {view.startYear}
					{/if}
				</div>
			{/if}
		</div>
	</div>

	<HeroFieldBlocks {impactTiles} {productionTiles} productionLabel={cfg.productionLabel} />

	<div class="hero-body">
		{#if leaderRows.length > 0}
			<dl class="leaders">
				{#each leaderRows as row (row.label)}
					<div class="leader">
						<dt>{row.label}</dt>
						<dd>
							{#each row.items as it (it.text)}
								{#if it.href}
									<a href={it.href}>{it.text}</a>
								{:else}
									<span>{it.text}</span>
								{/if}
							{/each}
						</dd>
					</div>
				{/each}
			</dl>
		{/if}

		<div class="era">
			{#if timeline}
				<TimelineChart {timeline} />
			{:else}
				<h2>In The Last Decade</h2>
				<div class="era-chart" bind:clientHeight={ticksHeight} bind:clientWidth={ticksWidth}>
					<YearTicks
						bottomStacks={view.yearlyPapers}
						topStacks={view.yearlyCites}
						fullHeight={ticksHeight}
						fullWidth={ticksWidth}
						showBottom={!isHitPaper}
						end={METHODOLOGY.yearlyCounts[1]}
					/>
				</div>
			{/if}
			{#if isHitPaper}
				<a
					class="dag-link"
					href={doi ? `https://doi.org/${doi}` : `https://openalex.org/${semanticId}`}
					target="_blank"
					rel="noopener">{doi ? `doi.org/${doi}` : 'OpenAlex'} →</a
				>
			{/if}
		</div>
	</div>

	{#if isHitPaper && (abstract || abstractLoading)}
		<details class="abstract" bind:open={abstractExpanded}>
			<summary><h2>Abstract</h2></summary>
			{#if abstract}
				<p class="abstract-text" class:abstract-truncated={!abstractExpanded}>{abstract}</p>
			{:else}
				<p class="abstract-loading">loading…</p>
			{/if}
		</details>
	{/if}
</div>

<style>
	.hero {
		display: flex;
		flex-direction: column;
		gap: 24px;
	}

	.hero-top {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 24px;
		flex-wrap: wrap;
	}

	h1 {
		font-size: clamp(var(--text-2xl), 5.5vw, 3.2rem);
		flex: 1 1 auto;
		min-width: 0;
	}

	.stat {
		text-align: right;
		flex-shrink: 0;
	}

	.stat-big {
		font-weight: 700;
		font-size: var(--text-xl);
		white-space: nowrap;
	}

	.stat-sub {
		font-size: var(--text-sm);
		opacity: 0.8;
		margin-top: 2px;
	}

	.hero-body {
		display: flex;
		gap: 48px;
		align-items: flex-start;
		justify-content: center;
		flex-wrap: wrap;
	}

	/* Leaders size to their content (capped); the chart grows to absorb the remaining width so it
	   reaches the edge instead of leaving a gap. On ultra-wide screens the chart caps and the pair
	   centers, so neither block floats. */
	.leaders {
		flex: 0 1 auto;
		max-width: 620px;
		/* Cap at the readable 280px on desktop but never exceed the row on a phone (else it forces a
		   page-level horizontal scrollbar). */
		min-width: min(280px, 100%);
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.leader {
		display: grid;
		grid-template-columns: minmax(6rem, 10rem) 1fr;
		column-gap: 14px;
		align-items: baseline;
		min-width: 0;
	}

	.leader dt {
		display: flex;
		align-items: baseline;
		font-weight: 700;
		font-size: var(--text-sm);
		text-transform: uppercase;
		letter-spacing: 0.06em;
		white-space: nowrap;
		opacity: 0.75;
	}

	.leader dt::after {
		content: '';
		flex: 1;
		margin-left: 10px;
		border-bottom: 2px dotted currentColor;
		opacity: 0.5;
		transform: translateY(-3px);
	}

	.leader dd {
		margin: 0;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
		font-size: var(--text-base);
		/* Long journal / co-author names must break instead of forcing the 1fr column past its track —
		   `anywhere` (unlike break-word) collapses min-content so the grid can shrink on a phone. */
		overflow-wrap: anywhere;
	}

	.leader dd a:hover {
		text-decoration: underline;
	}

	.era {
		flex: 1 1 320px;
		max-width: 760px;
		min-width: min(280px, 100%);
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.era h2 {
		text-align: left;
		margin: 0;
	}

	.era-chart {
		position: relative;
		width: 100%;
		aspect-ratio: 2.5;
		min-height: 180px;
	}

	.dag-link {
		font-size: var(--text-sm);
		opacity: 0.4;
		color: var(--color-text);
		transition: opacity 0.15s;
	}

	.dag-link:hover {
		opacity: 0.8;
	}

	.abstract summary {
		cursor: pointer;
		list-style: none;
	}

	.abstract summary::-webkit-details-marker {
		display: none;
	}

	.abstract summary h2 {
		display: inline;
		font-size: var(--text-sm);
		font-weight: normal;
		opacity: 0.55;
		text-align: left;
	}

	.abstract p {
		font-size: var(--text-base);
		line-height: var(--lh-body);
		opacity: 0.85;
	}

	.abstract-text.abstract-truncated {
		display: -webkit-box;
		-webkit-line-clamp: 4;
		line-clamp: 4;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.abstract-loading {
		opacity: 0.35;
		font-size: var(--text-sm);
	}

	@media (max-width: 700px) {
		.stat {
			text-align: left;
			/* Drop onto its own full-width row so the subtitle (papers · citations · …) wraps instead of
			   forcing a single overflowing line — flex-shrink:0 otherwise pins it to its max-content width. */
			flex-basis: 100%;
			min-width: 0;
		}
	}
</style>
