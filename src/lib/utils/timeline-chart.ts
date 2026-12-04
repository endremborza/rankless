import type { TimelineLine, TimelineSeries } from '$lib/wire/rankless_server/responses';
import type { TimelineGroup, TimelineView } from '$lib/wire/rankless_rs/timeline';
import type { ValueType } from '$lib/wire/rankless_trees/metrics';
import { formatValue } from '$lib/table-utils';
import { niceTicks } from '$lib/utils/year-ticks';

// A value's height on the axis, 0 at its bottom and 1 at its top, and the gridline values.
type Axis = { at: (v: number) => number; ticks: number[] };

// The fewest years a zoom narrows to.
export const MIN_ZOOM_YEARS = 5;
// The least room between years a rank view keeps, and the most years it spans at any width: ranks
// read only over a stretch, so it opens on the latest years and its zoom stays within them.
const RANK_YEAR_PX = 22;
const RANK_MAX_YEARS = 25;
// The rank steps a rank axis labels when it has no room for every rank.
const RANK_STEPS = [1, 2, 5, 10, 20, 25, 50, 100, 200, 500, 1000];
// How near an edge of the brush's mark a press grabs it.
const BRUSH_EDGE_PX = 10;
export const AXIS_TICKS = 3;
// The round multiples a log axis puts its gridlines on, within each power of ten.
const MULTIPLE_STEPS = [1, 1.25, 1.5, 2, 2.5, 3, 4, 5, 7.5];
// How far an axis reaches past the values shown: this share of their span, a multiple's at least
// `MULTIPLE_PAD` in log2 on either side.
const PAD_SHARE = 0.08;
const MULTIPLE_PAD = 0.15;

// The axis fitted to the drawn values shown: a multiple on a log scale around them, widened to the
// round multiples either side when none falls inside; any other value on a linear one
// (`linearAxis`); gridlines on round values inside either.
export function fitAxis(type: ValueType['type'], values: number[]): Axis {
	if (type !== 'multiple') return linearAxis(values);
	const logs = values.length > 0 ? values.map(Math.log2) : [0];
	const [min, max] = [Math.min(...logs), Math.max(...logs)];
	const pad = Math.max((max - min) * PAD_SHARE, MULTIPLE_PAD);
	let [lo, hi] = [2 ** (min - pad), 2 ** (max + pad)];
	if (roundMultiples(lo, hi).length === 0)
		[lo, hi] = [roundMultiples(lo / 10, lo).at(-1)!, roundMultiples(hi, hi * 10)[0]];
	const [llo, lhi] = [Math.log2(lo), Math.log2(hi)];
	return { at: (v) => (Math.log2(v) - llo) / (lhi - llo), ticks: multipleTicks(lo, hi) };
}

// A linear axis from 0 to just past the largest of `values`.
function linearAxis(values: number[]): Axis {
	const max = Math.max(...values, 0);
	if (max <= 0) return { at: () => 0, ticks: [0] };
	const top = max * (1 + PAD_SHARE);
	return { at: (v) => v / top, ticks: [0, ...niceTicks(top, AXIS_TICKS)] };
}

// The round multiples between `lo` and `hi`, ascending; a span of a power of ten always holds one.
function roundMultiples(lo: number, hi: number): number[] {
	const all: number[] = [];
	for (let e = Math.floor(Math.log10(lo)); e <= Math.ceil(Math.log10(hi)); e++)
		for (const st of MULTIPLE_STEPS) {
			const v = +(st * 10 ** e).toPrecision(3);
			if (v >= lo && v <= hi) all.push(v);
		}
	return all;
}

// The round multiples between `lo` and `hi`, thinned evenly to about `AXIS_TICKS`, 1× kept.
function multipleTicks(lo: number, hi: number): number[] {
	const all = roundMultiples(lo, hi);
	const k = Math.max(1, Math.ceil(all.length / (AXIS_TICKS + 1)));
	const one = all.indexOf(1);
	return all.filter((_, i) => i % k === (one >= 0 ? one % k : 0));
}

// A gridline's label: the round value it sits on in full, which a value's rounded format could
// misstate.
export function axisLabel(type: ValueType['type'], t: number): string {
	if (type === 'multiple') return `${t}×`;
	if (type === 'share') return `${+(t * 100).toPrecision(12)}%`;
	return formatValue(type, t);
}

export type BrushMode = 'new' | 'move' | 'lo' | 'hi';

// What a press at `x` does to the brush's mark from `xLo` to `xHi`: stretch an edge, move a mark
// narrower than the strip (`partial`), or start a new one. Inside the mark an edge's zone stops
// short of its middle, so a narrow mark keeps a middle to move it by.
export function brushMode(x: number, xLo: number, xHi: number, partial: boolean): BrushMode {
	const inner = Math.min(BRUSH_EDGE_PX, (xHi - xLo) / 4);
	if (x >= xLo - BRUSH_EDGE_PX && x <= xLo + inner) return 'lo';
	if (x >= xHi - inner && x <= xHi + BRUSH_EDGE_PX) return 'hi';
	return partial && x > xLo && x < xHi ? 'move' : 'new';
}

// Whether a value has a place on the axis: a multiple's log scale has none for 0.
export function drawn(type: ValueType['type'], v: number | null): v is number {
	return v != null && (type !== 'multiple' || v > 0);
}

// Each line's colour slot, by first appearance over every metric's drawn lines and then over the
// ones only a rank view shows, so a line keeps its colour when the metric or the view changes.
export function lineSlots(metrics: TimelineSeries[]): Map<string, number> {
	const slots = new Map<string, number>();
	const add = (ls: TimelineLine[]) => {
		for (const l of ls) if (!slots.has(lineKey(l))) slots.set(lineKey(l), slots.size);
	};
	for (const m of metrics) add(m.lines.slice(0, m.shown));
	for (const m of metrics) add(m.lines);
	return slots;
}

// Each line's place among the lines with a drawn value in each year, 1 the highest, ties in line
// order; null in a year it has none. O(years × lines log lines).
export function yearRanks(
	type: ValueType['type'],
	lines: (number | null)[][]
): (number | null)[][] {
	const out = lines.map((l) => l.map((): number | null => null));
	const years = Math.max(0, ...lines.map((l) => l.length));
	for (let i = 0; i < years; i++) {
		const ranked = lines
			.map((l, k) => [k, l[i] ?? null] as const)
			.filter((e): e is readonly [number, number] => drawn(type, e[1]))
			.sort((a, b) => b[1] - a[1] || a[0] - b[0]);
		ranked.forEach(([k], r) => (out[k][i] = r + 1));
	}
	return out;
}

// An SVG path through rank positions, each step an S-curve level at both ends (`brokenPath`).
export function bumpPath(points: ([number, number] | null)[]): string {
	return brokenPath(points, (a, b) => {
		const mid = ((a[0] + b[0]) / 2).toFixed(1);
		return `C${mid},${a[1].toFixed(1)} ${mid},${b[1].toFixed(1)} ${xy(b)}`;
	});
}

// A series' ranks by year, 1 the highest: among every entity of its kind (or of its country) where it
// carries them, else among its own lines of its first line's kind, so a line of another kind (an
// institution's country) is never ranked.
export function seriesRanks(s: TimelineSeries): (number | null)[][] {
	const none = (l: TimelineLine) => l.values.map(() => null);
	if (s.rankScope !== 'peers') return s.lines.map((l) => l.ranks ?? none(l));
	const kind = s.lines[0].rootType;
	return yearRanks(
		s.value.type,
		s.lines.map((l) => (l.rootType === kind ? l.values : none(l)))
	);
}

// The ranks a rank axis from `first` to `last` labels: every one while a rank has `minPx` of height,
// else the multiples of the finest `RANK_STEPS` step that does, and `first` where it keeps apart.
export function rankTicks(first: number, last: number, pxPerRank: number, minPx: number): number[] {
	const step = RANK_STEPS.find((s) => s * pxPerRank >= minPx) ?? RANK_STEPS.at(-1)!;
	const out: number[] = [];
	for (let r = Math.max(step, Math.ceil(first / step) * step); r <= last; r += step) out.push(r);
	if (step > 1 && (out.length === 0 || (out[0] - first) * 2 >= step)) out.unshift(first);
	return out;
}

// The most years a rank view across `plotW` spans: `RANK_YEAR_PX` apart, at least
// `MIN_ZOOM_YEARS`, at most `RANK_MAX_YEARS`.
export function rankYears(plotW: number): number {
	return Math.min(RANK_MAX_YEARS, Math.max(MIN_ZOOM_YEARS, Math.floor(plotW / RANK_YEAR_PX) + 1));
}

// The first year from `lo` to `hi` where any of `rows` has a value (`has`), where a view starts so
// that no years stand empty before its lines; `lo` when none does.
export function firstWithValue<T>(
	rows: T[][],
	lo: number,
	hi: number,
	has: (v: T | undefined) => boolean
): number {
	for (let i = lo; i <= hi; i++) if (rows.some((r) => has(r[i]))) return i;
	return lo;
}

// The first year from `lo` to `hi` a view of `s` draws anything in: a rank among `ranks` in a rank
// view, else a drawn value of its shown lines; `lo` when none does.
export function firstDrawn(
	s: TimelineSeries,
	ranks: (number | null)[][] | null,
	lo: number,
	hi: number
): number {
	return ranks
		? firstWithValue(ranks, lo, hi, (r) => r != null)
		: firstWithValue(
				s.lines.slice(0, s.shown).map((l) => l.values),
				lo,
				hi,
				(v) => drawn(s.value.type, v ?? null)
			);
}

// The year indices from `from` to `hi`.
export function yearSpan(from: number, hi: number): number[] {
	return Array.from({ length: hi - from + 1 }, (_, k) => from + k);
}

// The years a rank view opens on: the latest `rankYears`, none before year index `first`.
export function rankWindow(n: number, plotW: number, first: number): [number, number] {
	return [Math.max(first, n - rankYears(plotW)), n - 1];
}

// The years a zoom shows, narrowed to within `span` years before its end and to none before year
// index `first`; none where it ends too soon after `first` to keep `MIN_ZOOM_YEARS`, as a zoom
// made on another series can.
export function zoomedYears(
	[lo, hi]: [number, number],
	span: number,
	first: number
): [number, number] | null {
	return hi - first < MIN_ZOOM_YEARS - 1 ? null : [Math.max(lo, hi - span, first), hi];
}

// Where year index `i` sits across a plot of `plotW` from `left` showing `from` to `hi`; a single
// year sits in its middle.
export function plotX(
	left: number,
	plotW: number,
	from: number,
	hi: number
): (i: number) => number {
	return (i) => left + (hi > from ? ((i - from) / (hi - from)) * plotW : plotW / 2);
}

// A pointer's distance from the left edge of the element handling it.
export function pointerX(e: PointerEvent): number {
	return e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
}

// The year index nearest a pointer at `px` over such a plot; none off it.
export function hoverYear(
	px: number,
	left: number,
	plotW: number,
	from: number,
	hi: number
): number | null {
	if (px < left || px > left + plotW) return null;
	const k = Math.round(((px - left) / Math.max(plotW, 1)) * (hi - from));
	return from + Math.min(Math.max(k, 0), hi - from);
}

// The served series by group, the groups in served order: the sections a series is picked from.
export function seriesGroups(metrics: TimelineSeries[]): [TimelineGroup, TimelineSeries[]][] {
	const out = new Map<TimelineGroup, TimelineSeries[]>();
	for (const s of metrics) (out.get(s.group) ?? out.set(s.group, []).get(s.group)!).push(s);
	return [...out];
}

// A line's values as heights in an overview strip on their axis (`fitAxis`), 0 at its bottom and 1
// at its top, none where a value is not drawn.
export function valueHeights(
	type: ValueType['type'],
	values: (number | null)[]
): (number | null)[] {
	return heightsOn(
		(vs) => fitAxis(type, vs),
		values.map((v) => (drawn(type, v) ? v : null))
	);
}

// A line's ranks as such heights on a linear axis, 1 the highest and the worst a rank above the
// bottom.
export function rankHeights(ranks: (number | null)[]): (number | null)[] {
	const worst = Math.max(1, ...ranks.filter((r): r is number => r != null));
	return heightsOn(
		linearAxis,
		ranks.map((r) => (r == null ? null : worst + 1 - r))
	);
}

function heightsOn(axisOf: (vs: number[]) => Axis, values: (number | null)[]): (number | null)[] {
	const axis = axisOf(values.filter((v): v is number => v != null));
	return values.map((v) => (v == null ? null : axis.at(v)));
}

// The series `view` shows for the one picked (`id`): itself where it offers that view, else the
// first of its measure that does (an institution's share of its country's ranks as its share of the
// world's), else the first of its group, else the first.
export function inView(metrics: TimelineSeries[], id: string, view: TimelineView): TimelineSeries {
	const picked = metrics.find((s) => s.id === id) ?? metrics[0];
	const offered = metrics.filter((s) => s.views.includes(view));
	return (
		(offered.includes(picked) ? picked : undefined) ??
		offered.find((s) => s.measure === picked.measure) ??
		offered.find((s) => s.group === picked.group) ??
		offered[0] ??
		picked
	);
}

export function lineKey(l: TimelineLine): string {
	return `${l.rootType}/${l.semanticId}`;
}

// An SVG path straight through the points (`brokenPath`).
export function linePath(points: ([number, number] | null)[]): string {
	return brokenPath(points, (_, b) => `L${xy(b)}`);
}

// An SVG path through the points, each step from the one before drawn by `step`, broken where a
// point is missing; a point alone between breaks gets a zero-length stroke, which a round line cap
// paints as a dot.
function brokenPath(
	points: ([number, number] | null)[],
	step: (a: [number, number], b: [number, number]) => string
): string {
	let d = '';
	let prev: [number, number] | null = null;
	let run = 0;
	for (const p of [...points, null]) {
		if (p == null) {
			if (run === 1) d += 'h0';
			run = 0;
		} else {
			d += run === 0 ? `M${xy(p)}` : step(prev!, p);
			run++;
		}
		prev = p;
	}
	return d;
}

function xy([x, y]: [number, number]): string {
	return `${x.toFixed(1)},${y.toFixed(1)}`;
}

// Label heights moved apart by at least `gap`, kept between `top` and `bottom`, each as near its
// line's end as that allows.
export function spreadLabels(ys: number[], top: number, bottom: number, gap: number): number[] {
	const order = ys.map((_, i) => i).sort((a, b) => ys[a] - ys[b]);
	const out = [...ys];
	let prev = top - gap;
	for (const i of order) out[i] = prev = Math.max(out[i], prev + gap);
	let next = bottom + gap;
	for (const i of order.reverse()) out[i] = next = Math.min(out[i], next - gap);
	return out;
}
