import { describe, expect, it } from 'vitest';
import { fmtDate, fmtMoney, tidy } from './bills';

describe('bank text formatting', () => {
	it('money', () => {
		expect(fmtMoney('₹ 12223.04')).toBe('₹12,223.04');
		expect(fmtMoney('- ₹3,779.00')).toBe('-₹3,779');
		expect(fmtMoney('')).toBe('');
	});
	it('dates', () => {
		expect(fmtDate('30th Oct 2026')).toMatch(/^30-Oct/);
		expect(fmtDate('due soon')).toBe('due soon');
	});
	it('lines', () => {
		expect(tidy('paid ₹ 588.82 · 06 Nov 2026')).toMatch(/^paid ₹588\.82 · 06-Nov/);
	});
});
