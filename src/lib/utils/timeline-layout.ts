import type { TimelineLine } from '$lib/wire/rankless_server/responses';
import { FONT_SIZE_PX } from '$lib/constants';
import { CHAR_W, gutterWidth } from '$lib/utils/cards';
import { plotX, yearSpan } from '$lib/utils/timeline-chart';
import { spacedYearStep } from '$lib/utils/year-ticks';

// The measures a timeline's plots share: text size, the monospace glyph advance label widths are
// estimated from, how far below a label's middle its baseline sits and how far above the chart's
// bottom the years' sits, the key stroke before a name and its thickness, the gaps, the least room
// between two names, the margins, the most of the width the names take, and how faint the lines
// not brought forward go.
export const TEXT_PX = FONT_SIZE_PX * 0.75;
const CHAR_PX = TEXT_PX * CHAR_W.mono;
export const BASELINE_PX = TEXT_PX * 0.35;
export const YEAR_BASELINE_PX = TEXT_PX * 0.4;
export const KEY_PX = 14;
export const KEY_STROKE_PX = 2.6;
export const GAP_PX = 6;
export const LABEL_GAP_PX = TEXT_PX * 1.25;
export const TOP_PX = TEXT_PX;
export const BOTTOM_PX = TEXT_PX * 2;
export const LABEL_SHARE = 0.34;
export const DIM_OPACITY = 0.18;

// The categorical colours of `routes/styles.css`; a line past them, or one only a rank view
// shows, is drawn muted.
const SERIES_SLOTS = 5;
export const MUTED_SERIES = 'color-mix(in srgb, currentColor 30%, transparent)';

export function seriesColor(slot: number): string {
	return slot < SERIES_SLOTS ? `var(--color-series-${slot})` : MUTED_SERIES;
}

// The fewest characters of a name beside the plot; a chart too narrow for that draws its names in a
// legend under the plot instead.
const MIN_LABEL_CHARS = 18;

export function isCompact(width: number): boolean {
	return width * LABEL_SHARE < nameNeed(MIN_LABEL_CHARS);
}

// What precedes a name beside the plot: a gap, the key and a gap.
export const NAME_LEAD_PX = GAP_PX + KEY_PX + GAP_PX;

// The room a name of `chars` characters takes beside the plot, its lead included.
function nameNeed(chars: number): number {
	return NAME_LEAD_PX + chars * CHAR_PX;
}

// The years a plot labels, every `step`th year.
export function yearAxis(
	{ from, hi, perYear }: PlotLayout,
	startYear: number
): { step: number; years: number[] } {
	const step = spacedYearStep(perYear, CHAR_PX, startYear);
	return { step, years: yearSpan(from, hi).filter((i) => (startYear + i) % step === 0) };
}

// Where a plot of the year indices `from` to `hi` sits across `width`: past a gutter for the axis
// labels `gutter`, short of the room beside it for names of `chars` characters, or of a gap where a
// legend under it names its lines (`compact`). `nameW` is the room the names themselves get,
// `perYear` the room between years, `x` where a year index sits.
export type PlotLayout = {
	from: number;
	hi: number;
	left: number;
	plotW: number;
	perYear: number;
	nameW: number;
	x: (i: number) => number;
};

export function plotLayout(
	width: number,
	gutter: string[],
	chars: number,
	compact: boolean,
	from: number,
	hi: number
): PlotLayout {
	const left = gutterWidth(gutter, TEXT_PX, GAP_PX);
	const room = nameRoom(width, chars);
	const plotW = Math.max(0, width - left - (compact ? GAP_PX : room.room));
	return {
		from,
		hi,
		left,
		plotW,
		perYear: plotW / Math.max(hi - from, 1),
		nameW: room.nameW,
		x: plotX(left, plotW, from, hi)
	};
}

// The room beside a plot for names of `chars` characters, at most `LABEL_SHARE` of `width`, and
// what of it the names themselves get.
function nameRoom(width: number, chars: number): { room: number; nameW: number } {
	const room = Math.min(width * LABEL_SHARE, nameNeed(chars));
	return { room, nameW: room - NAME_LEAD_PX };
}

// Whether line `k` is faded while `focus` brings another forward, and the opacity a plot's line,
// name or key is faded to.
export function dimmed(focus: number | null, k: number): boolean {
	return focus != null && focus !== k;
}

export function focusOpacity(focus: number | null, k: number): number | null {
	return dimmed(focus, k) ? DIM_OPACITY : null;
}

// The colour line `k` is keyed in: `color`, or the text colour for a muted line brought forward.
export function focusColor(focus: number | null, k: number, muted: boolean, color: string): string {
	return muted && focus === k ? 'currentColor' : color;
}

// A gridline across a plot: its height, its label in the gutter, and whether it marks the axis's
// reference value.
export type Gridline = { y: number; label: string; ref?: boolean };

// A line's name beside the plot: its place `k` in the series, the text, the height of its last
// value, and how it is drawn.
export type EndName = {
	k: number;
	text: string;
	line: TimelineLine;
	entity: boolean;
	muted: boolean;
	color: string;
	y: number;
};

// A line as a year's readout or a narrow chart's legend lists it: `k` its place in the series, its
// rank and value where shown.
export type ReadoutRow = {
	k: number;
	color: string;
	name: string;
	entity: boolean;
	muted: boolean;
	rank?: number;
	value?: string;
};
