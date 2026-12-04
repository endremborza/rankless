import type { TimelineLine } from '$lib/wire/rankless_server/responses';
import { FONT_SIZE_PX } from '$lib/constants';
import { CHAR_W, gutterWidth } from '$lib/utils/cards';
import { plotX } from '$lib/utils/timeline-chart';
import { spacedYearStep } from '$lib/utils/year-ticks';

// The measures a timeline's plots share: text size, the monospace glyph advance label widths are
// estimated from, how far below a label's middle its baseline sits and how far above the chart's
// bottom the years' sits, the key stroke before a name and its thickness, the gaps, the least room
// between two names, the margins, the most of the width the names take, and how faint the lines
// not brought forward go.
export const TEXT_PX = FONT_SIZE_PX * 0.75;
export const CHAR_PX = TEXT_PX * CHAR_W.mono;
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
	return width * LABEL_SHARE - NAME_LEAD_PX < MIN_LABEL_CHARS * CHAR_PX;
}

// What precedes a name beside the plot: a gap, the key and a gap.
const NAME_LEAD_PX = GAP_PX + KEY_PX + GAP_PX;

// The years a plot of `plotW` from year index `from` to `hi` labels, every `step`th year.
export function yearAxis(
	from: number,
	hi: number,
	plotW: number,
	startYear: number
): { step: number; years: number[] } {
	const step = spacedYearStep(plotW / Math.max(hi - from, 1), CHAR_PX, startYear);
	const years = Array.from({ length: hi - from + 1 }, (_, k) => from + k);
	return { step, years: years.filter((i) => (startYear + i) % step === 0) };
}

// Where a plot of the year indices `from` to `hi` sits across `width`: past a gutter for the axis
// labels `gutter`, short of the room beside it for names of `chars` characters, or of a gap where a
// legend under it names its lines (`compact`). `nameW` is the room the names themselves get, `x`
// where a year index sits.
export type PlotLayout = {
	from: number;
	hi: number;
	left: number;
	plotW: number;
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
	return { from, hi, left, plotW, nameW: room.nameW, x: plotX(left, plotW, from, hi) };
}

// The room beside a plot for names of `chars` characters, at most `LABEL_SHARE` of `width`, and
// what of it the names themselves get.
function nameRoom(width: number, chars: number): { room: number; nameW: number } {
	const room = Math.min(width * LABEL_SHARE, NAME_LEAD_PX + chars * CHAR_PX);
	return { room, nameW: room - NAME_LEAD_PX };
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
