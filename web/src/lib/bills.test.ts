import { describe, expect, it } from 'vitest';
import { fmtDate, fmtMoney, tidy } from './bills';

describe('bank text formatting', () => {
	it('money', () => {
		expect(fmtMoney('₹ 11847.06')).toBe('₹11,847.06');
		expect(fmtMoney('- ₹3,610.00')).toBe('-₹3,610');
		expect(fmtMoney('')).toBe('');
	});
	it('dates', () => {
		expect(fmtDate('30th Oct 2026')).toMatch(/^30-Oct/);
		expect(fmtDate('due soon')).toBe('due soon');
	});
	it('lines', () => {
		expect(tidy('paid ₹ 412.35 · 06 Nov 2026')).toMatch(/^paid ₹412\.35 · 06-Nov/);
	});
});
