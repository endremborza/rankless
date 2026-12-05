import { describe, it, expect } from 'vitest';
import {
	axisLabel,
	AXIS_TICKS,
	brushMode,
	bumpPath,
	firstWithValue,
	fitAxis,
	hoverYear,
	inView,
	linePath,
	rankHeights,
	rankTicks,
	rankWindow,
	rankYears,
	seriesRanks,
	spreadLabels,
	valueHeights,
	yearRanks,
	zoomedYears,
	MIN_ZOOM_YEARS
} from './timeline-chart';
import type { TimelineLine, TimelineSeries } from '$lib/wire/rankless_server/responses';

describe('fitAxis', () => {
	it('fits a multiple axis to the values shown, gridlines on round multiples inside it', () => {
		const narrow = fitAxis('multiple', [0.9, 1.2]);
		expect(narrow.at(0.9)).toBeGreaterThan(0);
		expect(narrow.at(1.2)).toBeLessThan(1);
		expect(narrow.at(0.5)).toBeLessThan(0);
		expect(narrow.ticks).toContain(1);
		const wide = fitAxis('multiple', [0.6, 16]);
		expect(wide.ticks.length).toBeLessThanOrEqual(AXIS_TICKS + 1);
		expect(wide.ticks.every((t) => wide.at(t) >= 0 && wide.at(t) <= 1)).toBe(true);
	});

	it('widens a multiple axis with no round multiple inside to the ones either side', () => {
		const flat = fitAxis('multiple', [1.7, 1.78]);
		expect(flat.ticks.length).toBeGreaterThan(0);
		expect(flat.ticks.every((t) => flat.at(t) >= 0 && flat.at(t) <= 1)).toBe(true);
		expect(flat.at(1.7)).toBeGreaterThan(0);
		expect(flat.at(1.78)).toBeLessThan(1);
	});

	it('runs a share axis from 0 to just past the largest value, gridlines inside it', () => {
		const axis = fitAxis('share', [0.0012, 0.041]);
		expect(axis.ticks[0]).toBe(0);
		expect(axis.at(0)).toBe(0);
		expect(axis.at(0.041)).toBeLessThan(1);
		expect(axis.at(0.041)).toBeGreaterThan(0.9);
		expect(axis.ticks.every((t) => axis.at(t) <= 1)).toBe(true);
	});
});

describe('linePath', () => {
	it('lifts the pen over a missing value', () => {
		expect(linePath([[0, 1], [1, 2], null, [3, 4], [4, 5]])).toBe(
			'M0.0,1.0L1.0,2.0M3.0,4.0L4.0,5.0'
		);
	});

	it('gives a value with no drawn neighbour a stroke of its own, which a round cap paints', () => {
		expect(linePath([[0, 1], null, [2, 3]])).toBe('M0.0,1.0h0M2.0,3.0h0');
		expect(linePath([[0, 1]])).toBe('M0.0,1.0h0');
	});
});

describe('axisLabel', () => {
	it('names the round value a share gridline sits on, however small', () => {
		const axis = fitAxis('share', [0.00086]);
		expect(axis.ticks).toEqual([0, 0.00025, 0.0005, 0.00075]);
		expect(axis.ticks.map((t) => axisLabel('share', t))).toEqual([
			'0%',
			'0.025%',
			'0.05%',
			'0.075%'
		]);
		expect(axisLabel('share', 0.125)).toBe('12.5%');
		expect(axisLabel('multiple', 1.25)).toBe('1.25×');
	});
});

describe('brushMode', () => {
	it('grabs an edge near it and moves a mark pressed in its middle', () => {
		expect(brushMode(105, 100, 300, true)).toBe('lo');
		expect(brushMode(296, 100, 300, true)).toBe('hi');
		expect(brushMode(200, 100, 300, true)).toBe('move');
		expect(brushMode(200, 0, 300, false)).toBe('new');
		expect(brushMode(50, 100, 300, true)).toBe('new');
	});

	it('keeps a middle to move by in a mark narrower than both edge zones', () => {
		expect(brushMode(108.5, 100, 117, true)).toBe('move');
		expect(brushMode(99, 100, 117, true)).toBe('lo');
		expect(brushMode(118, 100, 117, true)).toBe('hi');
	});
});

describe('spreadLabels', () => {
	it('moves crowded labels apart within the bounds and leaves free ones alone', () => {
		const ys = spreadLabels([50, 51, 90], 0, 100, 10);
		expect(Math.abs(ys[0] - ys[1])).toBeGreaterThanOrEqual(10);
		expect(ys[2]).toBe(90);
		const edge = spreadLabels([99, 100], 0, 100, 10);
		expect(Math.max(...edge)).toBeLessThanOrEqual(100);
	});
});

describe('yearRanks', () => {
	it('orders the lines with a value in each year, highest first, ties in line order', () => {
		const ranks = yearRanks('share', [
			[0.1, 0.3, null],
			[0.2, 0.3, 0.5],
			[0.05, 0.1, 0.4]
		]);
		expect(ranks).toEqual([
			[2, 1, null],
			[1, 2, 1],
			[3, 3, 2]
		]);
	});

	it('leaves a multiple of 0 unranked, since its axis has no place for it', () => {
		expect(yearRanks('multiple', [[0], [1.2]])).toEqual([[null], [1]]);
	});
});

describe('bumpPath', () => {
	it('steps between ranks on level-ended curves and lifts the pen over a gap', () => {
		expect(bumpPath([[0, 10], [20, 30], null, [60, 5]])).toBe(
			'M0.0,10.0C10.0,10.0 10.0,30.0 20.0,30.0M60.0,5.0h0'
		);
	});
});

describe('seriesRanks', () => {
	const line = (rootType: string, values: number[]): TimelineLine => ({
		name: rootType,
		semanticId: rootType,
		rootType,
		values,
		ranks: null
	});

	it('ranks peers among the lines of their kind, never beside a line of another', () => {
		const ranks = seriesRanks({
			id: 'timeline_vs_expected',
			rankId: 'timeline_vs_expected',
			value: { type: 'multiple' },
			measure: 'vsExpected',
			group: 'efficiency',
			views: ['lines', 'ranks'],
			rankScope: 'peers',
			own: true,
			shown: 3,
			cohort: null,
			lines: [
				line('institutions', [1.2, 0.8]),
				line('countries', [2, 2]),
				line('institutions', [0.9, 1.1])
			]
		});
		expect(ranks).toEqual([
			[1, 2],
			[null, null],
			[2, 1]
		]);
	});
});

describe('inView', () => {
	const series = (
		id: string,
		measure: TimelineSeries['measure'],
		group: TimelineSeries['group'],
		views: TimelineSeries['views']
	) => ({ id, measure, group, views }) as TimelineSeries;
	const all = [
		series('country citations', 'citations', 'volume', ['lines']),
		series('world papers', 'papers', 'volume', ['lines', 'ranks']),
		series('world citations', 'citations', 'volume', ['lines', 'ranks']),
		series('vs expected', 'vsExpected', 'efficiency', ['lines', 'ranks']),
		series('hit rate', 'hitRate', 'efficiency', ['ranks'])
	];

	it('keeps a series in a view it offers, else turns to one of its measure, else of its group', () => {
		expect(inView(all, 'world papers', 'ranks').id).toBe('world papers');
		expect(inView(all, 'country citations', 'ranks').id).toBe('world citations');
		expect(inView(all, 'hit rate', 'lines').id).toBe('vs expected');
	});
});

describe('rankHeights', () => {
	it('stands rank 1 highest and the worst a step above the bottom, keeping gaps', () => {
		const [one, three, gap, two] = rankHeights([1, 3, null, 2]);
		expect(gap).toBeNull();
		expect(one! > two! && two! > three! && three! > 0 && one! <= 1).toBe(true);
		expect(two! - three!).toBeCloseTo(one! - two!);
	});
});

describe('valueHeights', () => {
	it('puts the values on their axis, none where one is not drawn', () => {
		const [one, zero, two, gap] = valueHeights('multiple', [1, 0, 2, null]);
		expect([zero, gap]).toEqual([null, null]);
		expect(two! > one! && one! > 0 && two! < 1).toBe(true);
		expect(valueHeights('share', [0, 0.5])[0]).toBe(0);
	});
});

describe('rankWindow', () => {
	it('opens on the latest years that fit, never under the fewest a zoom allows', () => {
		const [lo, hi] = rankWindow(70, 200, 0);
		expect(hi).toBe(69);
		expect(hi - lo + 1).toBeGreaterThanOrEqual(MIN_ZOOM_YEARS);
		expect(hi - lo + 1).toBeLessThan(70);
		expect(rankWindow(70, 0, 0)).toEqual([70 - MIN_ZOOM_YEARS, 69]);
		expect(rankWindow(4, 2000, 0)).toEqual([0, 3]);
	});

	it('never spans a long record whole, however wide, nor years before the first ranked', () => {
		expect(rankYears(1e6)).toBe(rankYears(2e6));
		expect(rankWindow(70, 1e6, 0)[0]).toBeGreaterThan(0);
		expect(rankWindow(70, 1e6, 60)).toEqual([60, 69]);
	});
});

describe('zoomedYears', () => {
	it('narrows a zoom to the span and to none before the first year with data', () => {
		expect(zoomedYears([10, 40], 20, 0)).toEqual([20, 40]);
		expect(zoomedYears([10, 40], 50, 25)).toEqual([25, 40]);
	});

	it('drops a zoom that ends too soon after the first year to keep the fewest years', () => {
		expect(zoomedYears([5, 15], 50, 30)).toBeNull();
		expect(zoomedYears([5, 30 + MIN_ZOOM_YEARS - 2], 50, 30)).toBeNull();
		expect(zoomedYears([5, 30 + MIN_ZOOM_YEARS - 1], 50, 30)).toEqual([
			30,
			30 + MIN_ZOOM_YEARS - 1
		]);
	});
});

describe('hoverYear', () => {
	it('picks the nearest year under the pointer, none off the plot', () => {
		expect(hoverYear(105, 100, 200, 10, 20)).toBe(10);
		expect(hoverYear(300, 100, 200, 10, 20)).toBe(20);
		expect(hoverYear(195, 100, 200, 10, 20)).toBe(15);
		expect(hoverYear(99, 100, 200, 10, 20)).toBeNull();
		expect(hoverYear(301, 100, 200, 10, 20)).toBeNull();
		expect(hoverYear(150, 100, 200, 10, 10)).toBe(10);
	});
});

describe('firstWithValue', () => {
	it('starts at the first year any row has a value, within the range', () => {
		const rows = [
			[null, null, 3, 4],
			[null, 2, null, 5]
		];
		const has = (v: number | null | undefined) => v != null;
		expect(firstWithValue(rows, 0, 3, has)).toBe(1);
		expect(firstWithValue(rows, 2, 3, has)).toBe(2);
		expect(firstWithValue([[null, null]], 0, 1, has)).toBe(0);
	});
});

describe('rankTicks', () => {
	it('labels every rank while each has room', () => {
		expect(rankTicks(1, 5, 20, 18)).toEqual([1, 2, 3, 4, 5]);
	});

	it('labels round ranks, and the first where it keeps apart, on a crowded axis', () => {
		expect(rankTicks(21, 166, 2, 18)).toEqual([
			21, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160
		]);
		expect(rankTicks(28, 61, 2, 18)).toEqual([30, 40, 50, 60]);
	});
});
