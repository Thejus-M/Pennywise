import { describe, expect, it } from 'vitest';
import { billView, fmtDate, fmtMoney, tidy } from './bills';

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

describe('part-paid and overdue bills', () => {
	// A card with a ₹10,000 bill, ₹4,000 paid since it, nothing new spent.
	const card = (extra = {}) => ({
		last4: '0220', bank: 'HDFC', total_outstanding: '₹ 6000.00', last_statement_amount: '₹ 10000.00',
		unbilled_purchases: '₹ 0.00', unsettled_amount: '', unbilled_credits: '', dueDate: '2026-12-02', paidSinceBill: 4000, ...extra
	});
	it('says how much of the bill is paid and what is left', () => {
		const v = billView(card(), false, '2026-11-21');
		expect(v.pill).toBe('PART PAID');
		expect(v.line2).toMatch(/^₹4,000 of ₹10,000 paid · ₹6,000 left/);
	});
	it('is overdue only after the due day, not on it', () => {
		expect(billView(card(), false, '2026-12-02').pill).toBe('PART PAID');
		expect(billView(card(), false, '2026-12-03').pill).toBe('OVERDUE');
	});
	it('leaves a bill with nothing paid, or marked paid, as the widget shows it', () => {
		expect(billView(card({ paidSinceBill: 0 }), false, '2026-11-21').partPaid).toBeNull();
		expect(billView(card(), true, '2026-11-21').partPaid).toBeNull();
	});
});
