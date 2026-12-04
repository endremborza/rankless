import { type Page, type Route } from '@playwright/test';
import { createHash } from 'crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'fs';
import { join } from 'path';
import { TREE_SPECS } from '../src/lib/wire/rankless_server/responses';
import { expect, test } from './coverage/fixtures';
import { BASE_URL } from './e2e-env';
import { sitemapEntityUrls } from './helpers';

// A page reached by client navigation shows what a fresh load of its URL shows. Each test opens a
// page, moves every control on it off its default (`perturb`), follows a link to another page and
// compares what is drawn there with that page loaded afresh, then goes back and does the same for
// the page it left. Every ordered pair of entity types runs, same type included, since the entity
// route reuses one page component for all of them, and every ordered pair of table roots. A
// snapshot reads the drawn text, the state of every control and the marks of every chart, so a
// selection, a loaded list or a chart that outlives its entity shows up without naming it here.

test.describe.configure({ mode: 'parallel', timeout: 180_000 });

// A route callback still waiting on OpenAlex when its test ends must not fail that test.
test.afterEach(async ({ page }) => page.unrouteAll({ behavior: 'ignoreErrors' }));

const ROOT_TYPES = Object.keys(TREE_SPECS.specs);
const PER_TYPE = 2;
const FORCED: Record<string, string[]> = {
	subfields: ['/subfields/geophysics'], // two distinct authors share a name here → duplicate key
	// open-access papers whose abstracts OpenAlex serves; the sitemap's first ones have none
	'hit-papers': ['/hit-papers/10.3847/1538-3881/aabc4f', '/hit-papers/10.1051/0004-6361/201833051']
};
const TABLE_HOME = '/institutions/table';
const SCOPE = '#main-content';

// Controls `perturb` moves, by kind. `click` names the shared buttons that change what a page shows
// without leaving it: the control class (Rank, Add, Narrow), sortable headers, a works page's load.
const CONTROLS = {
	select: 'select',
	check: 'input[type=checkbox]',
	range: 'input[type=range]',
	slider: '[role=slider]',
	toggle: 'button[aria-pressed]',
	expand: '[aria-expanded="false"]',
	details: 'details:not([open]) > summary',
	click: 'button.control, .sort-btn, th.sortable, .load-more'
};
type Kind = keyof typeof CONTROLS;
const MAX_PASSES = 3;
const SLIDER_STEPS = 3;
const SETTLE_POLL_MS = 300;
const SETTLE_TIMEOUT_MS = 30_000;
const PROBE = 'data-nav-probe';
const OPENALEX_TRIES = 3;
const OPENALEX_BACKOFF_MS = 1000;

// Svelte runtime errors always link to svelte.dev/e/<code>; that plus a raw pageerror covers crashes.
const SVELTE_ERROR = /svelte\.dev\/e\/|each_key_duplicate/i;

type Region = { text: string; controls: string[]; marks: string[] };
type Snapshot = { head: string[]; regions: Record<string, Region> };

// OpenAlex answers once per URL for the whole run, through files every worker shares in the run's
// output directory, so a page's abstracts and paper details are the same in its fresh load and its
// navigated one and OpenAlex sees each request once. A request that still fails after its retries
// fails the same way everywhere.
type OpenAlexAnswer =
	| { status: number; headers: Record<string, string>; body: string }
	| { failed: string };

async function askOpenAlex(route: Route): Promise<OpenAlexAnswer> {
	let failed = '';
	for (let attempt = 1; attempt <= OPENALEX_TRIES; attempt++) {
		try {
			const resp = await route.fetch();
			const body = (await resp.body()).toString('base64');
			return { status: resp.status(), headers: resp.headers(), body };
		} catch (e) {
			failed = String(e);
			await new Promise((r) => setTimeout(r, OPENALEX_BACKOFF_MS * attempt));
		}
	}
	return { failed };
}

async function serveOpenAlex(route: Route): Promise<void> {
	const dir = join(test.info().project.outputDir, 'openalex');
	const file = join(dir, createHash('sha1').update(route.request().url()).digest('hex'));
	if (!existsSync(file)) {
		const answer = await askOpenAlex(route);
		mkdirSync(dir, { recursive: true });
		writeFileSync(`${file}.${process.pid}`, JSON.stringify(answer));
		renameSync(`${file}.${process.pid}`, file);
	}
	const answer: OpenAlexAnswer = JSON.parse(readFileSync(file, 'utf8'));
	if ('failed' in answer) await route.abort('failed');
	else await route.fulfill({ ...answer, body: Buffer.from(answer.body, 'base64') });
}

// The requests a page has open; a page is settled only once none are and its snapshot holds still.
function inFlight(page: Page): () => number {
	let open = 0;
	page.on('request', () => open++);
	page.on('requestfinished', () => open--);
	page.on('requestfailed', () => open--);
	return () => open;
}

function errorSink(page: Page): string[] {
	const errors: string[] = [];
	page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
	page.on('console', (m) => {
		if (m.type() === 'error' && SVELTE_ERROR.test(m.text())) errors.push(`console: ${m.text()}`);
	});
	return errors;
}

async function snapshot(page: Page): Promise<Snapshot> {
	return page.evaluate((scope) => {
		const norm = (s: string | null | undefined) => (s ?? '').replace(/\s+/g, ' ').trim();
		const meta = (sel: string, att: string) => document.querySelector(sel)?.getAttribute(att) ?? '';
		const control = (el: Element): string => {
			const name = el.getAttribute('aria-label') ?? norm(el.textContent).slice(0, 40);
			if (el instanceof HTMLSelectElement) return `select ${name}=${el.value}`;
			if (el instanceof HTMLInputElement)
				return `input ${name}=${el.type === 'checkbox' ? el.checked : el.value}`;
			if (el instanceof HTMLDetailsElement) return `details ${name}=${el.open}`;
			const state = ['aria-pressed', 'aria-expanded', 'aria-valuetext', 'aria-sort']
				.map((a) => el.getAttribute(a))
				.filter((v) => v !== null);
			return `${el.tagName.toLowerCase()} ${name}=${state.join(',')}`;
		};
		const marks = (svg: SVGSVGElement): string => {
			const counts = new Map<string, number>();
			for (const el of svg.querySelectorAll('path, rect, circle, line, polyline, polygon, text'))
				counts.set(el.tagName, (counts.get(el.tagName) ?? 0) + 1);
			const texts = [...svg.querySelectorAll('text')].map((t) => norm(t.textContent));
			return `${[...counts].map(([t, c]) => `${t}:${c}`).join(' ')} | ${texts.join(' · ')}`;
		};
		const root = document.querySelector(scope);
		const regions: Record<string, Region> = {};
		[...(root?.children ?? [])].forEach((child, i) => {
			const el = child as HTMLElement;
			const states =
				'select, input, details, [aria-pressed], [aria-expanded], [role=slider], [aria-sort]';
			regions[el.id || `${el.tagName.toLowerCase()}#${i}`] = {
				text: norm(el.innerText),
				controls: [...el.querySelectorAll(states)].map(control),
				marks: [...el.querySelectorAll('svg')].map((s) => marks(s as SVGSVGElement))
			};
		});
		return {
			head: [
				document.title,
				meta('meta[name="description"]', 'content'),
				meta('link[rel="canonical"]', 'href'),
				meta('meta[property="og:image"]', 'content')
			],
			regions
		};
	}, SCOPE);
}

// Where two snapshots differ, one line per difference; a text gives the stretch around its first
// differing character.
function differences(want: Snapshot, got: Snapshot): string[] {
	const out: string[] = [];
	want.head.forEach(
		(w, i) => w !== got.head[i] && out.push(`head[${i}]: "${w}" ≠ "${got.head[i]}"`)
	);
	const ids = new Set([...Object.keys(want.regions), ...Object.keys(got.regions)]);
	for (const id of ids) {
		const w = want.regions[id];
		const g = got.regions[id];
		if (!w || !g) {
			out.push(`${id}: ${w ? 'missing after navigation' : 'only after navigation'}`);
			continue;
		}
		if (w.text !== g.text) {
			let at = 0;
			while (w.text[at] === g.text[at]) at++;
			const cut = (s: string) => s.slice(Math.max(0, at - 60), at + 60);
			out.push(`${id} text: fresh "…${cut(w.text)}…" ≠ navigated "…${cut(g.text)}…"`);
		}
		for (const field of ['controls', 'marks'] as const) {
			const n = Math.max(w[field].length, g[field].length);
			for (let i = 0; i < n; i++) {
				if (w[field][i] !== g[field][i]) {
					out.push(`${id} ${field}[${i}]: fresh "${w[field][i]}" ≠ navigated "${g[field][i]}"`);
					break;
				}
			}
		}
	}
	return out;
}

const same = (a: Snapshot, b: Snapshot) => JSON.stringify(a) === JSON.stringify(b);

// The snapshot once no request is open and it holds still between two polls.
async function settled(page: Page, open: () => number): Promise<Snapshot> {
	await page.mouse.move(0, 0);
	const deadline = Date.now() + SETTLE_TIMEOUT_MS;
	let prev: Snapshot | null = null;
	while (Date.now() < deadline) {
		await page.waitForTimeout(SETTLE_POLL_MS);
		if (open() > 0) {
			prev = null;
			continue;
		}
		const cur = await snapshot(page);
		if (prev && same(prev, cur)) return cur;
		prev = cur;
	}
	throw new Error(`${page.url()} did not settle within ${SETTLE_TIMEOUT_MS} ms`);
}

async function fresh(page: Page, open: () => number, url: string): Promise<Snapshot> {
	await page.goto(url, { waitUntil: 'load' });
	return settled(page, open);
}

// Moves one control off where it stands; false when it has nowhere to go.
async function act(page: Page, kind: Kind, id: string): Promise<boolean> {
	const el = page.locator(`[${PROBE}="${id}"]`);
	if (!(await el.isVisible()) || (await el.isDisabled().catch(() => false))) return false;
	switch (kind) {
		case 'select': {
			const value = await el.evaluate((s: HTMLSelectElement) => {
				const other = [...s.options].filter((o) => !o.disabled && o.value && o.value !== s.value);
				return other.at(-1)?.value ?? null;
			});
			if (value === null) return false;
			await el.selectOption(value);
			return true;
		}
		case 'range': {
			const [value, min, max] = await el.evaluate((r: HTMLInputElement) => [r.value, r.min, r.max]);
			await el.fill(value === min ? max : min);
			return true;
		}
		case 'slider':
			await el.focus();
			for (let i = 0; i < SLIDER_STEPS; i++) await page.keyboard.press('ArrowLeft');
			return true;
		case 'toggle':
			// One press per toggle group, on a button that is not already pressed.
			if (
				await el.evaluate(
					(b, probe) =>
						b.getAttribute('aria-pressed') === 'true' ||
						b.parentElement!.hasAttribute(`${probe}-pressed`),
					PROBE
				)
			)
				return false;
			await el.evaluate((b, probe) => b.parentElement!.setAttribute(`${probe}-pressed`, ''), PROBE);
			await el.click();
			return true;
		default:
			await el.click();
			return true;
	}
}

// Every control in the page moved off its default, in passes so that controls a move reveals are
// moved too. A move that leaves the page is undone. Returns what was moved.
async function perturb(page: Page, open: () => number): Promise<string[]> {
	const moved: string[] = [];
	const path = () => new URL(page.url()).pathname;
	const home = path();
	for (let pass = 0; pass < MAX_PASSES; pass++) {
		const found: [Kind, string, string][] = (await page.evaluate(
			({ scope, controls, probe, pass }) => {
				const root = document.querySelector(scope)!;
				const out: [string, string, string][] = [];
				let n = 0;
				for (const [kind, sel] of Object.entries(controls))
					for (const el of root.querySelectorAll(sel)) {
						if (el.hasAttribute(probe)) continue;
						const id = `${pass}-${n++}`;
						el.setAttribute(probe, id);
						const name =
							el.getAttribute('aria-label') ?? (el.textContent ?? '').trim().slice(0, 30);
						out.push([kind, id, `${kind} ${name}`]);
					}
				return out;
			},
			{ scope: SCOPE, controls: CONTROLS, probe: PROBE, pass }
		)) as [Kind, string, string][];
		if (found.length === 0) break;
		for (const [kind, id, name] of found) {
			if (!(await act(page, kind, id))) continue;
			moved.push(name);
			if (path() !== home) {
				await page.goBack();
				await page.waitForURL((u) => u.pathname === home);
			}
			await settled(page, open);
		}
	}
	return moved;
}

// A click on a link to `url`: the page's own where it shows one, else one injected, so that
// SvelteKit's router takes it either way.
async function follow(page: Page, url: string): Promise<void> {
	await page.mouse.move(0, 0);
	const own = page.locator(`${SCOPE} a[href="${url}"]:visible`).first();
	if ((await own.count()) > 0) await own.click();
	else
		await page.evaluate((u) => {
			const a = document.createElement('a');
			a.href = u;
			a.textContent = 'nav';
			document.body.appendChild(a);
			a.click();
		}, url);
	await page.waitForURL((u) => decodeURIComponent(u.pathname) === decodeURIComponent(url), {
		timeout: 20_000
	});
}

async function entities(type: string): Promise<string[]> {
	const forced = FORCED[type] ?? [];
	const listed = (await sitemapEntityUrls(type, PER_TYPE)).filter((u) => !forced.includes(u));
	const urls = [...forced, ...listed].slice(0, PER_TYPE);
	expect(urls.length, `not enough sitemap entries for ${type}`).toBe(PER_TYPE);
	return urls;
}

// The page to go to from `from`: the first entity of `type` it links to, else the sitemap's.
async function target(page: Page, from: string, type: string): Promise<string> {
	const linked = await page.evaluate(
		({ scope, type, from }) =>
			[...document.querySelectorAll(`${scope} a[href^="/${type}/"]`)]
				.map((a) => a.getAttribute('href')!)
				.find((h) => h !== from && h.split('/').length === 3 && !h.endsWith('/table')),
		{ scope: SCOPE, type, from }
	);
	if (linked) return linked;
	const [first, second] = await entities(type);
	return first === from ? second : first;
}

async function roundTrip(page: Page, from: string, to: (page: Page) => Promise<string>) {
	const errors = errorSink(page);
	const open = inFlight(page);
	await page.route(/^https:\/\/api\.openalex\.org\//, serveOpenAlex);

	await page.goto(from, { waitUntil: 'load' });
	await settled(page, open);
	const dest = await to(page);
	const destFresh = await fresh(page, open, dest);
	const fromFresh = await fresh(page, open, from);

	const moved = await perturb(page, open);
	const left = page.url();
	expect(moved.length, `no control on ${from} to move`).toBeGreaterThan(0);
	const leftFresh = left === new URL(from, left).href ? fromFresh : null;

	await follow(page, dest);
	const there = await settled(page, open);
	expect(
		differences(destFresh, there),
		`${dest} after leaving ${from} (moved: ${moved.join('; ')})`
	).toEqual([]);

	await page.goBack();
	await page.waitForURL((u) => u.href === left);
	const back = await settled(page, open);
	const want = leftFresh ?? (await fresh(page, open, left));
	expect(differences(want, back), `${left} after going back from ${dest}`).toEqual([]);

	expect(errors, 'runtime errors').toEqual([]);
}

for (const type of ROOT_TYPES) {
	test(`a ${type} page snapshots the same on every fresh load`, async ({ page }) => {
		const open = inFlight(page);
		await page.route(/^https:\/\/api\.openalex\.org\//, serveOpenAlex);
		const [url] = await entities(type);
		const first = await fresh(page, open, url);
		expect(differences(first, await fresh(page, open, url))).toEqual([]);
	});
}

for (const from of ROOT_TYPES)
	for (const to of ROOT_TYPES)
		test(`${from} → ${to} shows what a fresh load shows`, async ({ page }) => {
			const [start] = await entities(from);
			await roundTrip(page, start, (p) => target(p, start, to));
		});

test('hit-paper abstracts load', async ({ page }) => {
	const open = inFlight(page);
	await page.route(/^https:\/\/api\.openalex\.org\//, serveOpenAlex);
	let loaded = 0;
	for (const url of FORCED['hit-papers']) {
		await fresh(page, open, url);
		await expect(page.locator('.abstract-loading'), `abstract stuck on ${url}`).toHaveCount(0);
		loaded += await page.locator('.abstract-text').count();
	}
	expect(loaded, 'no forced hit paper rendered its abstract').toBeGreaterThan(0);
});

// The roots the table page offers, from the links of its root switch.
async function tableRoots(): Promise<string[]> {
	const html = await (await fetch(`${BASE_URL}${TABLE_HOME}`)).text();
	const nav = html.match(/<nav class="root-switch[^"]*"[^>]*>(.*?)<\/nav>/s)?.[1] ?? '';
	return [...nav.matchAll(/href="([^"]+)"/g)].map(([, href]) => href);
}

for (const from of ROOT_TYPES)
	for (const to of ROOT_TYPES)
		if (from !== to)
			test(`${from} table → ${to} table shows what a fresh load shows`, async ({ page }) => {
				const roots = await tableRoots();
				const [start, dest] = [from, to].map((t) => roots.find((h) => h.startsWith(`/${t}/`)));
				test.skip(!start || !dest, 'not a table root');
				await roundTrip(page, start!, async () => dest!);
			});
