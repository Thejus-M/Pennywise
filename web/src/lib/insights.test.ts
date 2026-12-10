import { describe, expect, it } from 'vitest';
import { cardBillsInPeriod, tripsInPeriod, owedToMe, categorySpend, cumulative, dailySpend, daysInMonth, freshness, idealPace, shiftYm, weekSpend, spentToDay, usualMonthSpend, dailyIncome, fyOf, fyLabel, inPeriod, periodMonths, periodSummary, transfersOut, categoryChanges, topSources, balanceSeries } from './insights';
import * as M from './model/widget.js';

const rows = [
	{ id: '1', date: '2026-11-01', amount: -100, category: 'Food' },
	{ id: '2', date: '2026-11-01', amount: -50, category: 'Fuel' },
	{ id: '3', date: '2026-11-03', amount: 30, refundOf: '1', category: 'Food' },
	{ id: '4', date: '2026-11-03', amount: 500 },
	{ id: '5', date: '2026-11-04', amount: -200, transferId: '5>6' },
	{ id: '6', date: '2026-11-04', amount: 200, transferId: '5>6' },
	{ id: '7', date: '2026-10-31', amount: -999, category: 'Food' }
].map((t) => ({ currency: 'INR', ...t }));

describe('insights', () => {
	it('month helpers', () => {
		expect(daysInMonth('2026-02')).toBe(28);
		expect(shiftYm('2026-01', -1)).toBe('2025-12');
	});
	it('daily spend: a refund is not counted, its purchase only for the part kept', () => {
		const days = dailySpend(rows, '2026-11');
		expect(days[0]).toBe(120); // 100 less the 30 refunded, plus 50
		expect(days[2]).toBe(0); // the refund day: nothing
		const total = days.reduce((s, v) => s + v, 0);
		expect(total).toBe(periodSummary(rows, '2026-11').spent);
		expect(cumulative(days)[2]).toBe(120);
	});
	it('summary: refunds are neither income nor spending', () => {
		const s = periodSummary(rows, '2026-11');
		expect([s.spent, s.income, s.refunded, s.net]).toEqual([120, 500, 30, 380]);
	});
	it('category spend leaves refunds out and skips transfers', () => {
		const c = categorySpend(rows, '2026-11');
		expect(c.map((x) => [x.name, x.amount])).toEqual([
			['Food', 70],
			['Fuel', 50]
		]);
		expect(c.reduce((s, x) => s + x.share, 0)).toBeCloseTo(1);
	});
	it('spend to the same day', () => {
		expect(spentToDay(rows, '2026-11', 2)).toBe(120);
	});
	it('freshness', () => {
		const now = new Date('2026-11-20T12:00:00').getTime();
		expect(freshness('2026-11-20T09:00:00', 'done', now)).toBe('fresh');
		expect(freshness('2026-11-10T09:00:00', 'done', now)).toBe('stale');
		expect(freshness('2026-11-20T09:00:00', 'error', now)).toBe('failed');
		expect(freshness(undefined, undefined, now)).toBe('never');
		expect(freshness('2026-11-20T09:00:00', 'done', now, 48, true)).toBe('mismatch');
		expect(freshness('2026-11-19T09:00:00', 'done', now, 12)).toBe('stale');
	});
});

import { categoryUsual, heatDays, topPayees } from './insights';

describe('dashboard helpers', () => {
	const hist = [
		{ id: 'a', date: '2026-08-05', amount: -100, category: 'Food' },
		{ id: 'b', date: '2026-09-05', amount: -300, category: 'Food' },
		{ id: 'c', date: '2026-10-05', amount: -200, category: 'Food' },
		{ id: 'd', date: '2026-10-06', amount: -50, category: 'Fuel' },
		{ id: 'e', date: '2026-11-02', amount: -80, groupKey: 'g1', merchant: 'Cafe', category: 'Food' },
		{ id: 'f', date: '2026-11-03', amount: -20, groupKey: 'g1', merchant: 'Cafe', category: 'Food' },
		{ id: 'g', date: '2026-11-04', amount: -500, groupKey: 'g2', merchant: 'Rent' }
	];
	it('usual = median of the 3 months before', () => {
		const u = categoryUsual(hist, '2026-11');
		expect(u.get('Food')).toBe(200);
		expect(u.get('Fuel')).toBe(0);
	});
	it('top payees', () => {
		const p = topPayees(hist, '2026-11', (t) => t.merchant);
		expect(p.map((x) => [x.name, x.amount, x.count])).toEqual([
			['Rent', 500, 1],
			['Cafe', 100, 2]
		]);
	});
	it('heat days', () => {
		const h = heatDays(hist, '2026-11', ['2026-11-30']);
		expect(h).toHaveLength(30);
		expect(h[0].level).toBe(0);
		expect(h[3].level).toBe(4);
		expect(h[29].due).toBe(true);
	});
});

describe('ideal pace', () => {
	const row = (date: string, amount: number) => ({ id: date + amount, date, amount });
	it('usual month is the median of the months before, empty months left out', () => {
		const rows = [row('2026-08-03', -300), row('2026-09-10', -100), row('2026-10-02', -200)];
		expect(usualMonthSpend(rows, '2026-11')).toBe(200);
		expect(usualMonthSpend([row('2026-10-02', -500)], '2026-11')).toBe(500);
		expect(usualMonthSpend([], '2026-11')).toBe(0);
	});
	it('spreads the usual month evenly and ends at the whole of it', () => {
		const p = idealPace(300, 30);
		expect(p.length).toBe(30);
		expect(p[0]).toBe(10);
		expect(p[29]).toBe(300);
	});
});

describe('heat strip', () => {
	it('money in leaves out transfers and refunds', () => {
		const rows = [
			{ date: '2026-11-02', amount: 5000 },
			{ date: '2026-11-02', amount: 300, refundOf: 'x' },
			{ date: '2026-11-03', amount: 1000, transferId: 't' }
		];
		const inc = dailyIncome(rows, '2026-11');
		expect(inc[1]).toBe(5000);
		expect(inc[2]).toBe(0);
		expect(heatDays(rows, '2026-11')[1].income).toBe(5000);
	});
	it('week total runs Monday to Sunday and stays in the month', () => {
		const days = new Array(30).fill(10); // November 2026: the 1st is a Sunday
		expect(weekSpend(days, '2026-11', 0)).toBe(10); // Sun 1st: its week starts in October
		expect(weekSpend(days, '2026-11', 1)).toBe(70); // Mon 2nd to Sun 8th
		expect(weekSpend(days, '2026-11', 29)).toBe(10); // Mon 30th, alone in November
	});
});

describe('financial year', () => {
	it('splits on 1 April', () => {
		expect(fyOf('2026-03-31')).toBe('FY-2025');
		expect(fyOf('2026-04-01')).toBe('FY-2026');
		expect(fyLabel('FY-2026')).toBe('FY 26-27');
		expect(fyLabel('FY-1999')).toBe('FY 99-00');
	});
	it('holds April to March', () => {
		expect(inPeriod('2026-04-01', 'FY-2026')).toBe(true);
		expect(inPeriod('2027-03-31', 'FY-2026')).toBe(true);
		expect(inPeriod('2026-03-31', 'FY-2026')).toBe(false);
		expect(periodMonths('FY-2026')[0]).toBe('2026-04');
		expect(periodMonths('FY-2026')[11]).toBe('2027-03');
	});
	it('sums the months and counts category spend over the year', () => {
		const rows = [
			{ date: '2026-04-02', amount: -100, category: 'Food' },
			{ date: '2027-01-02', amount: -50, category: 'Food' },
			{ date: '2026-03-30', amount: -999, category: 'Food' },
			{ date: '2026-06-01', amount: 1000 }
		];
		const s = periodSummary(rows, 'FY-2026');
		expect(s.spent).toBe(150);
		expect(s.income).toBe(1000);
		expect(categorySpend(rows, 'FY-2026')[0].amount).toBe(150);
	});
});

describe('left out of spending', () => {
	it('sums the out side of transfers in the period, fee left out', () => {
		const rows = [
			{ date: '2026-11-02', amount: -5000, transferId: 'a' },
			{ date: '2026-11-02', amount: 5000, transferId: 'a' },
			{ date: '2026-11-03', amount: -2010, transferId: 'b', transferFee: 10 },
			{ date: '2026-11-04', amount: -300, transferSelf: true },
			{ date: '2026-10-30', amount: -999, transferId: 'c' },
			{ date: '2026-11-05', amount: -50 }
		];
		expect(transfersOut(rows, '2026-11')).toBe(7300);
	});
});

describe('bank charge on a transfer', () => {
	const rows = [{ date: '2026-11-03', amount: -2010, transferId: 'b', transferFee: 10 }, { date: '2026-11-03', amount: 2000, transferId: 'b' }];
	it('counts only the fee as spending, under bank fees', () => {
		expect(dailySpend(rows, '2026-11')[2]).toBe(10);
		expect(categorySpend(rows, '2026-11')).toEqual([{ name: 'Bank & Card Fees', amount: 10, count: 1, share: 1 }]);
		expect(periodSummary(rows, '2026-11').spent).toBe(10);
	});
});

describe('changes and sources', () => {
	it('ranks the biggest moves both ways, a missing category as a fall', () => {
		const list = [{ name: 'Food', amount: 900, share: 0.9, count: 3 }, { name: 'Fuel', amount: 100, share: 0.1, count: 1 }];
		const usual = new Map([['Food', 300], ['Fuel', 120], ['Rent', 5000]]);
		const ch = categoryChanges(list, usual);
		expect(ch.map((c) => c.name)).toEqual(['Rent', 'Food', 'Fuel']);
		expect(ch[0].change).toBe(-5000);
		expect(ch[1].change).toBe(600);
	});
	it('money-in sources leave out transfers and refunds', () => {
		const rows = [
			{ date: '2026-11-01', amount: 50000, groupKey: 'acme' },
			{ date: '2026-11-15', amount: 2000, groupKey: 'acme' },
			{ date: '2026-11-02', amount: 9000, groupKey: 'me', transferId: 'x' },
			{ date: '2026-11-03', amount: 300, groupKey: 'shop', refundOf: 'y' }
		];
		const s = topSources(rows, '2026-11', (t) => t.groupKey);
		expect(s).toEqual([{ key: 'acme', name: 'acme', amount: 52000, count: 2, category: '' }]);
	});
});

describe('balance series', () => {
	it('keeps the last balance of each day, oldest first, inside the window', () => {
		const rows = [
			{ accountId: 'A', date: '2026-11-20', balance: 900 },
			{ accountId: 'A', date: '2026-11-20', balance: 950 },
			{ accountId: 'A', date: '2026-11-10', balance: 1000, balanceDerived: true },
			{ accountId: 'B', date: '2026-11-15', balance: 5 },
			{ accountId: 'A', date: '2026-01-01', balance: 1 }
		];
		const s = balanceSeries(rows, 'A', '2026-11-21');
		expect(s.points).toEqual([{ date: '2026-11-10', balance: 1000 }, { date: '2026-11-20', balance: 900 }]);
		expect(s.derived).toBe(true);
	});
});

describe('categorySpend with item categories', () => {
	it('splits a bill by its categoryParts', () => {
		const rows: any[] = [{ id: 'a', date: '2026-11-02', amount: -300, category: 'Groceries',
			categoryParts: [{ category: 'Groceries', subcategory: '', amount: 240 }, { category: 'Personal Care', subcategory: '', amount: 60 }] }];
		const list = categorySpend(rows, '2026-11');
		expect(list.map((x) => [x.name, x.amount])).toEqual([['Groceries', 240], ['Personal Care', 60]]);
	});
});

describe('group payments', () => {
	const rows: any[] = [
		{ id: 'p', date: '2026-11-05', amount: -1200, category: 'Food Out', split: { myShare: 300, paid: 1200, people: [{ person: 'Aadesh', share: 300, settled: true }, { person: 'Riya', share: 600, settled: false }] } },
		{ id: 'b', date: '2026-11-06', amount: 300, repays: { repays: 'p', person: 'Aadesh' } }
	];
	it('counts only my share, and a repayment is not income', () => {
		const s = periodSummary(rows, '2026-11');
		expect([s.spent, s.income]).toEqual([300, 0]);
		expect(categorySpend(rows, '2026-11')[0].amount).toBe(300);
	});
	it('lists what is still owed', () => {
		expect(owedToMe(rows).map((o) => [o.person, o.amount])).toEqual([['Riya', 600]]);
	});
});

describe('only my part', () => {
	it('a credit put in Friend Settlement by hand is a payback, not income', () => {
		const rows: any[] = [
			{ id: 'f', date: '2026-11-07', amount: 230, category: 'Friend Settlement' },
			{ id: 's', date: '2026-11-07', amount: 1000, category: 'Salary' }
		];
		expect(periodSummary(rows, '2026-11').income).toBe(1000);
		expect(dailyIncome(rows, '2026-11')[6]).toBe(1000);
		expect(topSources(rows, '2026-11', (t: any) => t.category).map((x: any) => x.name)).toEqual(['Salary']);
	});
	it('a card bill paid but not matched (CRED, BBPS) is neither spend nor income', () => {
		const rows: any[] = [
			{ id: 'o', date: '2026-02-07', amount: -6412.50, accountType: 'checking', merchant: 'UPI-CRED CLUB-CRED.CLUB@AXISB-UTIB0000114-698729489828-PAYMENT ON CRED' },
			{ id: 'i', date: '2026-02-07', amount: 6416.50, accountType: 'credit', merchant: 'BBPS Payment received' },
			{ id: 'v', date: '2026-02-08', amount: -300, accountType: 'checking', merchant: 'UPI-DEMO CAFE-DEMO.CAFE@PTY-YESB0MCHUPI-612933706978-PAID VIA CRED', category: 'Food Out' }
		];
		const s = periodSummary(rows, '2026-02');
		expect([s.spent, s.income]).toEqual([300, 0]);
		expect(categorySpend(rows, '2026-02').map((x) => x.name)).toEqual(['Food Out']);
	});
	it('a split bill whose items of mine are in one other category counts there', () => {
		const rows: any[] = [{ id: 'g', date: '2026-11-02', amount: -900, category: 'Groceries', myCategory: { category: 'Personal Care', subcategory: '' },
			split: { myShare: 100, paid: 900, people: [{ person: 'Riya', share: 800, settled: false }] } }];
		expect(categorySpend(rows, '2026-11').map((x) => [x.name, x.amount])).toEqual([['Personal Care', 100]]);
	});
});

describe('trips', () => {
	const rows: any[] = [
		{ id: 'h', date: '2026-12-12', amount: -3000, category: 'Stay', tripId: 1 },
		{ id: 'd', date: '2026-12-13', amount: -1200, category: 'Food Out', tripId: 1, split: { myShare: 300, paid: 1200, people: [] } },
		{ id: 'j', date: '2027-01-02', amount: -500, category: 'Transport', tripId: 1 },
		{ id: 'g', date: '2026-12-20', amount: -100, category: 'Groceries' }
	];
	const trips = [{ id: 1, name: 'Goa', start: '2026-12-12', end: '2027-01-02', total: 3800 }];
	it('leaves trip rows out of everyday spending', () => {
		expect(categorySpend(rows, '2026-12').map((x) => x.name)).toEqual(['Groceries']);
		const s = periodSummary(rows, '2026-12');
		expect([s.spent, s.trips]).toEqual([100, 3300]);
		expect(usualMonthSpend(rows, '2027-02')).toBe(100);
	});
	it('shows each trip as one figure per period', () => {
		expect(tripsInPeriod(rows, trips, '2026-12')).toEqual([{ id: 1, name: 'Goa', start: '2026-12-12', end: '2027-01-02', total: 3800, amount: 3300, count: 2 }]);
		expect(tripsInPeriod(rows, trips, '2027-01')[0].amount).toBe(500);
	});
});

import { clipToMonth, inPeriod as inP, periodMonths as pMonths, periodName as pName, shiftPeriod as shiftP, periodRange as pRange } from './insights';
describe('custom range periods', () => {
	const p = 'R:2026-11-10:2026-12-05';
	it('range, months, membership', () => {
		expect(pRange(p)).toEqual(['2026-11-10', '2026-12-05']);
		expect(pMonths(p)).toEqual(['2026-11', '2026-12']);
		expect(inP('2026-11-10', p)).toBe(true);
		expect(inP('2026-12-06', p)).toBe(false);
	});
	it('shifts by its own length and clips to a month', () => {
		expect(shiftP('R:2026-11-10:2026-11-16', -1)).toBe('R:2026-11-03:2026-11-09');
		expect(clipToMonth(p, '2026-12')).toBe('R:2026-12-01:2026-12-05');
		expect(clipToMonth('R:2026-11-01:2026-12-31', '2026-11')).toBe('2026-11');
		expect(pName('R:2026-11-10:2026-11-16')).toMatch(/10 Nov.*16 Nov 2026/);
	});
});

// The SAME rows and numbers as the widget's tests/test_spend_rules_js.py: the widget and pennywise
// must count spending alike. Change both together.
const SPEND_ROWS = [
	{ id: 'a', date: '2026-11-02', amount: -1000, currency: 'INR' },
	{ id: 'b', date: '2026-11-03', amount: -900, currency: 'INR', split: { myShare: 300 } },
	{ id: 'c', date: '2026-11-04', amount: 600, currency: 'INR', repays: 'b' },
	{ id: 'd', date: '2026-11-05', amount: -500, currency: 'INR' },
	{ id: 'e', date: '2026-11-06', amount: 200, currency: 'INR', refundOf: 'd' },
	{ id: 'f', date: '2026-11-07', amount: -1000, currency: 'INR', transferId: 'f>g', transferFee: 10 },
	{ id: 'g', date: '2026-11-07', amount: 990, currency: 'INR', transferId: 'f>g' },
	{ id: 'h', date: '2026-11-08', amount: -400, currency: 'INR', tripId: 1 },
	{ id: 'i', date: '2026-11-09', amount: 5000, currency: 'INR' },
	{ id: 'j', date: '2026-10-30', amount: -50, currency: 'INR' }
];
describe('spend rules shared with the widget', () => {
	it('pennywise and the widget give the same month', () => {
		const p = periodSummary(SPEND_ROWS, '2026-11');
		expect(p).toEqual({ spent: 1610, income: 5000, refunded: 200, trips: 400, net: 2990 });
		const w: any = M.monthSummary(SPEND_ROWS, '2026-11-20');
		expect([w.spent, w.income, w.refunded, w.trips, w.net]).toEqual([p.spent, p.income, p.refunded, p.trips, p.net]);
	});
});

describe('card bills made in a period', () => {
	const card = { name: 'Platinum', last4: '3303', accountId: 'HDFC|credit|3303', billingDay: 20, statementDate: '2026-11-20',
		last_statement_amount: '₹4,000.00', total_outstanding: '₹4,000.00' };
	const rows: any[] = [
		{ id: '1', date: '2026-09-25', amount: -1000, accountId: 'HDFC|credit|3303' },
		{ id: '2', date: '2026-10-10', amount: -500, accountId: 'HDFC|credit|3303' },
		{ id: '3', date: '2026-10-12', amount: 100, accountId: 'HDFC|credit|3303', merchant: 'Cashback' },
		{ id: '4', date: '2026-10-15', amount: 3000, accountId: 'HDFC|credit|3303', merchant: 'BBPS Payment received', accountType: 'credit' },
		{ id: '5', date: '2026-10-21', amount: -700, accountId: 'HDFC|credit|3303' }
	];
	it('the bank figure for the statement its page shows', () => {
		const m = cardBillsInPeriod([card], rows, '2026-11', '2026-12-10');
		expect([m.total, m.exact, m.bills[0].closed]).toEqual([4000, true, '2026-11-20']);
	});
	it('an older bill is worked out from its cycle: purchases less credits, payments left out', () => {
		const m = cardBillsInPeriod([card], rows, '2026-10', '2026-12-10');
		expect([m.total, m.exact]).toEqual([1400, false]); // 1000 + 500 - 100 (21 Sep .. 20 Oct)
	});
	it('an FY adds every bill in it; a statement day not yet past is left out; no billing day: skipped', () => {
		const m = cardBillsInPeriod([card, { last4: '1', billingDay: 0 }], rows, 'FY-2026', '2026-11-20');
		expect(m.bills.map((b) => b.closed)).toEqual(['2026-10-20']);
	});
});
