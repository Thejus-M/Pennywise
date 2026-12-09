import { describe, expect, it } from 'vitest';
import { monthStrip } from './monthStrip';

describe('month strip', () => {
	it('this month first, then back to the oldest row, gaps filled', () => {
		const s = monthStrip(['2026-10-03', '2026-12-01', '2026-10-20'], '2027-01-05');
		expect(s.map((m) => m.ym)).toEqual(['2027-01', '2026-12', '2026-11', '2026-10']);
	});
	it('the year on the first month, where the year changes, and on the selected month', () => {
		const s = monthStrip(['2026-10-03'], '2027-02-01', '2026-11');
		expect(s.map((m) => m.label)).toEqual(['Feb 2027', 'Jan', 'Dec 2026', 'Nov 2026', 'Oct']);
	});
	it('no rows: only this month; bad dates are left out', () => {
		expect(monthStrip(['', 'x', '2026-13-01'], '2026-12-10')).toEqual([{ ym: '2026-12', label: 'Dec 2026' }]);
		expect(monthStrip([], '')).toEqual([]);
	});
});
