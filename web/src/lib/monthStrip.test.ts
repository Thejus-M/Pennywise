import { describe, expect, it } from 'vitest';
import { monthStrip } from './monthStrip';

describe('month strip', () => {
	it('left to right, old to new, gaps filled, this month last', () => {
		const s = monthStrip(['2026-10-03', '2026-12-01', '2026-10-20'], '2027-01-05');
		expect(s.map((m) => m.ym)).toEqual(['2026-10', '2026-11', '2026-12', '2027-01']);
	});
	it('the year on the first month, on January, on this month and on the selected month', () => {
		const s = monthStrip(['2026-10-03'], '2027-03-01', '2026-11');
		expect(s.map((m) => m.label)).toEqual(['Oct 2026', 'Nov 2026', 'Dec', 'Jan 2027', 'Feb', 'Mar 2027']);
	});
	it('no rows: only this month; bad dates are left out', () => {
		expect(monthStrip(['', 'x', '2026-13-01'], '2026-12-10')).toEqual([{ ym: '2026-12', label: 'Dec 2026' }]);
		expect(monthStrip([], '')).toEqual([]);
	});
});
