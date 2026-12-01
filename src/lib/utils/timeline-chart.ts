import type { TimelineLine, TimelineSeries } from '$lib/wire/rankless_server/responses';
import type { ValueType } from '$lib/wire/rankless_trees/metrics';
import { formatValue } from '$lib/table-utils';
import { niceTicks } from '$lib/utils/year-ticks';

// A value's height on the axis, 0 at its bottom and 1 at its top, and the gridline values.
export type Axis = { at: (v: number) => number; ticks: number[] };

// The fewest years a zoom narrows to.
export const MIN_ZOOM_YEARS = 5;
// How near an edge of the brush's mark a press grabs it.
const BRUSH_EDGE_PX = 10;
const AXIS_TICKS = 3;
// The round multiples a log axis puts its gridlines on, within each power of ten.
const MULTIPLE_STEPS = [1, 1.25, 1.5, 2, 2.5, 3, 4, 5, 7.5];
// How far an axis reaches past the values shown: this share of their span, a multiple's at least
// `MULTIPLE_PAD` in log2 on either side.
const PAD_SHARE = 0.08;
const MULTIPLE_PAD = 0.15;

// The axis fitted to the drawn values shown: a multiple on a log scale around them, widened to the
// round multiples either side when none falls inside; a share from 0 to just past the largest;
// gridlines on round values inside either.
export function fitAxis(type: ValueType['type'], values: number[]): Axis {
	if (type === 'multiple') {
		const logs = values.length > 0 ? values.map(Math.log2) : [0];
		const [min, max] = [Math.min(...logs), Math.max(...logs)];
		const pad = Math.max((max - min) * PAD_SHARE, MULTIPLE_PAD);
		let [lo, hi] = [2 ** (min - pad), 2 ** (max + pad)];
		if (roundMultiples(lo, hi).length === 0)
			[lo, hi] = [roundMultiples(lo / 10, lo).at(-1)!, roundMultiples(hi, hi * 10)[0]];
		const [llo, lhi] = [Math.log2(lo), Math.log2(hi)];
		return { at: (v) => (Math.log2(v) - llo) / (lhi - llo), ticks: multipleTicks(lo, hi) };
	}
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

// What a press at `x` does to the brush's mark from `xLo` to `xHi`: stretch an edge, move the mark,
// or start a new one. Inside the mark an edge's zone stops short of its middle, so a narrow mark
// keeps a middle to move it by.
export function brushMode(x: number, xLo: number, xHi: number, zoomed: boolean): BrushMode {
	const inner = Math.min(BRUSH_EDGE_PX, (xHi - xLo) / 4);
	if (x >= xLo - BRUSH_EDGE_PX && x <= xLo + inner) return 'lo';
	if (x >= xHi - inner && x <= xHi + BRUSH_EDGE_PX) return 'hi';
	return zoomed && x > xLo && x < xHi ? 'move' : 'new';
}

// Whether a value has a place on the axis: a multiple's log scale has none for 0.
export function drawn(type: ValueType['type'], v: number | null): v is number {
	return v != null && (type !== 'multiple' || v > 0);
}

// Each line's colour slot, by first appearance over every metric, so a line keeps its colour when
// the metric changes.
export function lineSlots(metrics: TimelineSeries[]): Map<string, number> {
	const slots = new Map<string, number>();
	for (const m of metrics)
		for (const l of m.lines) if (!slots.has(lineKey(l))) slots.set(lineKey(l), slots.size);
	return slots;
}

export function lineKey(l: TimelineLine): string {
	return `${l.rootType}/${l.semanticId}`;
}

// An SVG path through the points, broken where a value is missing; a point alone between breaks gets
// a zero-length stroke, which a round line cap paints as a dot.
export function linePath(points: ([number, number] | null)[]): string {
	let d = '';
	let run = 0;
	for (const p of [...points, null]) {
		if (p == null) {
			if (run === 1) d += 'h0';
			run = 0;
		} else {
			d += `${run > 0 ? 'L' : 'M'}${p[0].toFixed(1)},${p[1].toFixed(1)}`;
			run++;
		}
	}
	return d;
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
