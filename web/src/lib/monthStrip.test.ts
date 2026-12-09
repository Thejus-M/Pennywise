import { describe, expect, it } from 'vitest';
import { monthStrip } from './monthStrip';

describe('month strip', () => {
	it('fills the gaps, old to new, up to this month', () => {
		const s = monthStrip(['2026-10-03', '2026-12-01', '2026-10-20'], '2027-01-05');
		expect(s.map((m) => m.ym)).toEqual(['2026-10', '2026-11', '2026-12', '2027-01']);
	});
	it('shows the year on the first month, on January and on the selected month', () => {
		const s = monthStrip(['2026-11-03'], '2027-02-01', '2026-12');
		expect(s.map((m) => m.label)).toEqual(['Nov 2026', 'Dec 2026', 'Jan 2027', 'Feb']);
	});
	it('no rows: only this month; bad dates are left out', () => {
		expect(monthStrip(['', 'x', '2026-13-01'], '2026-12-10')).toEqual([{ ym: '2026-12', label: 'Dec 2026' }]);
		expect(monthStrip([], '')).toEqual([]);
	});
});
