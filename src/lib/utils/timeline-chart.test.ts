import { describe, it, expect } from 'vitest';
import { axisLabel, brushMode, fitAxis, linePath, spreadLabels } from './timeline-chart';

describe('fitAxis', () => {
	it('fits a multiple axis to the values shown, gridlines on round multiples inside it', () => {
		const narrow = fitAxis('multiple', [0.9, 1.2]);
		expect(narrow.at(0.9)).toBeGreaterThan(0);
		expect(narrow.at(1.2)).toBeLessThan(1);
		expect(narrow.at(0.5)).toBeLessThan(0);
		expect(narrow.ticks).toContain(1);
		const wide = fitAxis('multiple', [0.6, 16]);
		expect(wide.ticks.length).toBeLessThanOrEqual(4);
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
