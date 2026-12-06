# Unfinished / deferred features

Features that exist in the codebase (wholly or in part) but are **not shipping in the current
version** — kept here so they aren't lost between releases. None of these are reachable by users
on the live site; don't list them in the [v3 changelog](v2-to-v3-changes.md) or the homepage
showcase until they ship.

## Switched-off features — `lib/constants.ts`

Three features ship in every build but are released by a constant: `GAME_FEATURE_ON` (the footer "Games" link and the MCP page's link into CampusQuest), `MCP_FEATURE_ON` (the footer "Developers" link to `/mcp`) and `TIMELINE_FEATURE_ON` (the timeline on an institution's, a country's, a source's or a field's hero). The first two are `dev` — on in a dev server, off in production builds; the timeline is also on in a build for the alpha's origin. `true` releases a feature. A switched-off game or MCP page stays reachable at its URLs (`/game`, `/campus-quest`, `/mcp`, the hosted MCP endpoint) but is linked from nowhere. With the timeline off the hero shows the decade chart and the page load asks for no timeline; `/v1/timeline` and the timeline entries of the MCP's `get_methodology` stay served. So the Playwright suite tests the decade chart on its local production build and the timeline on the alpha (`make test-alpha`).

## Topic domination / leadership — partial

The **"★ originated <topic>"** flag _is_ live (shown in `PaperRainbow.svelte` for
`paper.createdTopic`). The broader **topic-leadership listing** (an entity's dominated topics) is
not: no component shows it, and the data path is only partly wired.

- `DominatedTopic` type in `src/lib/tree-types.ts`
- `TopicDominatorMarker` (`rankless_rs/src/common.rs`) + `rankless_rs/src/steps/derive_links3/topic_tags.rs`

## Timeline ranks within a country — built, unused

`RankScope::Country` (`rankless_rs/src/timeline.rs`) ranks a timeline's lines among their country's institutions with a page, computed per request (`TimelinePage::cohort`), and the rank view has a caption for it. No series list uses it.

## City population and role — stored, unread

`a2_init_atts` stores each GeoNames city's population (`city-populations`) and its `CityRole` (`city-roles`, from the feature code, `rankless_rs/src/cities.rs`). Nothing reads either; they are there for a peer distance that weighs place and for city pages.
