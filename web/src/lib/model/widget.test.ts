// Spot checks that the copied widget maths behaves as in the widget
// (cases from the widget's tests/test_model_js.py and test_dates_js.py).
import { describe, expect, it } from 'vitest';
import * as M from './widget.js';

describe('money', () => {
	it('uses Indian grouping and drops zero paise', () => {
		expect(M.formatGrouped(1234567.5)).toBe('12,34,567.50');
		expect(M.formatGrouped(100000)).toBe('1,00,000');
	});
	it('never shows -₹0 for float residue', () => {
		expect(M.formatAmount({ amount: 0.3 - 0.1 - 0.2, currency: 'INR' })).toBe('₹0');
		expect(M.formatAmount({ amount: -864.02, currency: 'INR' })).toBe('-₹864.02');
	});
	it('reads lakh and crore in amount input', () => {
		expect(M.parseAmountInput('1.5l')).toBe(150000);
		expect(M.parseAmountInput('2k')).toBe(2000);
	});
});

describe('dates', () => {
	it('labels day groups with the weekday', () => {
		expect(M.dateGroupLabel('2026-11-20', '2026-11-20')).toBe('Today · Friday, 20-Nov');
		expect(M.dateGroupLabel('2026-11-19', '2026-11-20')).toBe('Yesterday · Thursday, 19-Nov');
	});
	it('does not throw on a missing date', () => {
		expect(M.dateGroupLabel('', '2026-11-20')).toBe('No date');
	});
});

describe('transfers', () => {
	it('folds both legs into one card that adds nothing to the day total', () => {
		const a = { id: 'a', date: '2026-11-07', amount: -100, currency: 'INR', transferId: 'a>b' };
		const b = { id: 'b', date: '2026-11-07', amount: 100, currency: 'INR', transferId: 'a>b' };
		const groups = M.groupByDate(M.collapseTransfers([a, b], [{ id: 'a>b', matchedBy: 'ref' }], [a, b]), '2026-11-20');
		expect(groups).toHaveLength(1);
		expect(groups[0].rows).toHaveLength(1);
		expect(groups[0].total).toBe(0);
	});
});

describe('received', () => {
	const t = { receivedState: 'waiting', receiveBy: '2026-12-03' };
	it('is due on the day to ask, not before', () => {
		expect(M.receivedDue(t, '2026-12-02')).toBe(false);
		expect(M.receivedDue(t, '2026-12-03')).toBe(true);
		expect(M.receivedDue({ ...t, receivedState: 'received' }, '2026-12-09')).toBe(false);
	});
	it('chip says when it arrives, then asks', () => {
		expect(M.receivedChip(t, '2026-12-01')).toMatch(/^arrives 03-Dec/);
		expect(M.receivedChip(t, '2026-12-04')).toBe('Received?');
		expect(M.receivedChip({}, '2026-12-04')).toBe('');
	});
});

describe('bill split', () => {
	it('saves on the payment once linked, else on the bill', () => {
		expect(M.billSplitTarget({ id: 'rcpt-1', state: 'linked', transactionId: 't9' })).toBe('t9');
		expect(M.billSplitTarget({ id: 'rcpt-1', state: 'unmatched' })).toBe('rcpt-1');
	});
	it('a bill not linked stands in for its payment', () => {
		expect(M.billSplitStandIn({ id: 'rcpt-1', total: 4280, date: '2026-11-29', merchant: 'Pant' })).toMatchObject({ id: 'rcpt-1', amount: -4280, onBill: true });
		expect(M.billSplitStandIn({ id: 'rcpt-1', total: null })).toBeNull();
	});
	it('the list line', () => {
		expect(M.billSplitLine({ people: [{ person: 'Asha' }], owed: 1290 })).toBe('Split · 2 · ₹1,290 owed');
		expect(M.billSplitLine(null)).toBe('');
	});
});
