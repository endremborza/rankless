import { describe, it, expect } from 'vitest';
import {
	isValidEmail,
	purposesFor,
	purposesShown,
	sanitizePurposes,
	EMAIL_PURPOSE_KEYS
} from './email-consent';

describe('isValidEmail', () => {
	it('accepts a normal address', () => {
		expect(isValidEmail('jane.doe@uni-corvinus.hu')).toBe(true);
	});

	it('rejects malformed or non-string values', () => {
		expect(isValidEmail('nope')).toBe(false);
		expect(isValidEmail('a@b')).toBe(false);
		expect(isValidEmail('a @b.com')).toBe(false);
		expect(isValidEmail('')).toBe(false);
		expect(isValidEmail(null)).toBe(false);
		expect(isValidEmail(123)).toBe(false);
	});

	it('rejects overly long addresses', () => {
		expect(isValidEmail('a'.repeat(250) + '@b.com')).toBe(false);
	});
});

describe('sanitizePurposes', () => {
	it('keeps only known keys, in canonical order, deduped', () => {
		const [first, second] = EMAIL_PURPOSE_KEYS;
		const out = sanitizePurposes([second, 'bogus', first, second]);
		expect(out).toEqual([first, second]);
	});

	it('returns [] for non-array input', () => {
		expect(sanitizePurposes(EMAIL_PURPOSE_KEYS[0])).toEqual([]);
		expect(sanitizePurposes(null)).toEqual([]);
		expect(sanitizePurposes(undefined)).toEqual([]);
	});

	it('normalizes to canonical order regardless of input order', () => {
		const out = sanitizePurposes([...EMAIL_PURPOSE_KEYS].reverse());
		expect(out).toEqual(EMAIL_PURPOSE_KEYS);
	});
});

describe('purposesFor', () => {
	it('offers the profile-added notice only without a profile, profile changes only with one', () => {
		expect(purposesFor(false)).toContain('profile_added');
		expect(purposesFor(false)).not.toContain('profile_changes');
		expect(purposesFor(true)).toContain('profile_changes');
		expect(purposesFor(true)).not.toContain('profile_added');
	});

	it('leaves out the purposes offered to both when exclusive', () => {
		expect(purposesFor(false, true)).toEqual(['profile_added']);
	});
});

describe('purposesShown', () => {
	it('shows a held purpose the page does not offer, so it can be unticked', () => {
		const keys = purposesShown(purposesFor(true), ['profile_added']).map((p) => p.key);
		expect(keys).toEqual(EMAIL_PURPOSE_KEYS);
	});
});
