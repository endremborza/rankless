# Unfinished / deferred features

Features that exist in the codebase (wholly or in part) but are **not shipping in the current
version** — kept here so they aren't lost between releases. None of these are reachable by users
on the live site; don't list them in the [v3 changelog](v2-to-v3-changes.md) or the homepage
showcase until they ship.

## Switched-off features — `lib/constants.ts`

Two features ship in every build but are released by a constant: `GAME_FEATURE_ON` (the footer "Games" link and the MCP page's link into CampusQuest) and `MCP_FEATURE_ON` (the footer "Developers" link to `/mcp`). Each is `dev` — on in a dev server, off in production builds — and `true` releases it. A switched-off game or MCP page stays reachable at its URLs (`/game`, `/campus-quest`, `/mcp`, the hosted MCP endpoint) but is linked from nowhere.

## Topic domination / leadership — partial

The **"★ originated <topic>"** flag _is_ live (shown in `PaperRainbow.svelte` for
`paper.createdTopic`). The broader **topic-leadership listing** (an entity's dominated topics) is
not: the component is uncommitted WIP and the data path is only partly wired.

- `src/lib/components/DominatedTopics.svelte` — **untracked** (never committed)
- `DominatedTopic` type in `src/lib/tree-types.ts`
- `TopicDominatorMarker` (`rankless_rs/src/common.rs`) + `rankless_rs/src/steps/derive_links3/topic_tags.rs`

## City population and role — stored, unread

`a2_init_atts` stores each GeoNames city's population (`city-populations`) and its `CityRole` (`city-roles`, from the feature code, `rankless_rs/src/cities.rs`). Nothing reads either; they are there for a peer distance that weighs place and for city pages.
