// The same cases as the widget's tests (tests/test_split_shares_js.py, tests/test_cashew_split_import_js.py):
// both apps must give the same numbers.
import { describe, expect, it } from 'vitest';
import {
	balanceLine,
	cashewSplitToDetail,
	itemNameFits,
	convertLine,
	lineRest,
	lineShares,
	matchPersonName,
	parseCashewSplit,
	personInitials,
	splitColor,
	splitShares
} from './maths';

const ITEMS = [
	{ line: 1, amount: 60 },
	{ line: 2, amount: 40 }
];
const shares = (detail: any, paid = 110): any => splitShares(ITEMS, detail, paid);

describe('splitShares', () => {
	it('even, with tax and charges shared equally', () => {
		const r = shares({ people: ['A'], items: [{ line: 1, people: ['You', 'A'] }, { line: 2, people: ['A'] }] });
		expect([r.shares, r.mine, r.extras, r.ok]).toEqual([{ A: 75 }, 35, 10, true]);
	});
	it('percent, shares, and a line nobody ticked is mine', () => {
		let r = shares({ people: ['A', 'B'], items: [{ line: 1, people: ['A', 'B'], mode: 'percent', values: { A: 75, B: 25 } }] });
		expect([r.shares, r.mine, r.unassigned]).toEqual([{ A: 50, B: 20 }, 40, 1]);
		r = shares({ people: ['A'], items: [{ line: 1, people: ['You', 'A'], mode: 'shares', values: { You: 1, A: 2 } }, { line: 2, people: ['You'] }] });
		expect([r.shares, r.mine]).toEqual([{ A: 45 }, 65]);
	});
	it('₹ mode: a real gap is reported; rounding is not', () => {
		let r = shares({ people: ['A'], items: [{ line: 1, people: ['You', 'A'], mode: 'amount', values: { You: 20, A: 30 } }, { line: 2, people: ['You'] }] });
		expect(r.lineErrors).toEqual({ 1: 10 });
		expect(r.ok).toBe(false);
		r = shares({ people: ['A'], items: [{ line: 1, people: ['You', 'A'], mode: 'amount', values: { You: 30.03, A: 30.03 } }, { line: 2, people: ['You'] }] });
		expect([r.lineErrors, r.ok]).toEqual([{}, true]);
	});
	it('typed totals keep the paid amount; an imported split is never blocked by its lines', () => {
		const d: any = { people: ['A', 'B'], items: [{ line: 1, people: ['You', 'A', 'B'] }, { line: 2, people: ['You', 'A', 'B'] }], overrides: { A: 50 } };
		let r = shares(d);
		expect(r.shares.A).toBe(50);
		expect(r.mine + r.shares.A + r.shares.B).toBeCloseTo(110);
		d.overrides = { A: 200 };
		expect(shares(d).ok).toBe(false);
		r = shares({ people: ['A'], overrides: { A: 50 }, items: [{ line: 1, people: ['You', 'A'], mode: 'amount', values: { You: 10, A: 20 } }] });
		expect([r.ok, r.allFixed, r.shares.A, r.mine]).toEqual([true, true, 50, 60]);
	});
	it('adds up to the paid amount to the paisa', () => {
		const r = shares({ people: ['A', 'B'], items: [{ line: 1, people: ['You', 'A', 'B'] }, { line: 2, people: ['You', 'A', 'B'] }] }, 100.01);
		expect(r.mine + r.shares.A + r.shares.B).toBeCloseTo(100.01, 2);
	});
});

describe('lineShares', () => {
	const d = {
		items: [
			{ line: 2, people: ['P', 'AV'], mode: 'even' },
			{ line: 3, people: ['You', 'A'], mode: 'amount', values: { You: 15.45, A: 154.55 } },
			{ line: 4, people: ['A', 'B'], mode: 'shares', values: { A: 2, B: 1 } }
		]
	};
	it('each person with ₹ and % of one line', () => {
		expect(lineShares(d, 2, 560)).toEqual([{ name: 'P', amount: 280, pct: 50 }, { name: 'AV', amount: 280, pct: 50 }]);
		expect(lineShares(d, 3, 170).map((x: any) => x.pct)).toEqual([90.9, 9.1]);
		expect(lineShares(d, 4, 90).map((x: any) => [x.name, x.amount])).toEqual([['A', 60], ['B', 30]]);
		expect(lineShares(d, 9, 100)).toEqual([]);
	});
});

const TEXT = `Summary
Total  •  ₹3,420
 - - -
Meera  •  ₹305.64
Samplecheese Mandi (Special) (Quarter): ₹275
Pepsi 750ml: ₹15.45 / ₹170
CGST: ₹6.50 / ₹71.50
SGST : ₹6.50 / ₹71.50
 - - -
Arjuun  •  ₹310.64
Simple Arabian Mandi (Spl) (Half): ₹280 / ₹560
Pepsi 750ml: ₹15.45 / ₹170
CGST: ₹6.50 / ₹71.50
 - - -
Sanjay  •  ₹310.64
Simple Arabian Mandi (Spl) (Half): ₹280 / ₹560
Pepsi 750ml: ₹15.45 / ₹170
 - - -
`;

describe('Cashew split import', () => {
	it('reads the Summary', () => {
		const p: any = parseCashewSplit(TEXT);
		expect(p.total).toBe(3420);
		expect(p.people.map((x: any) => [x.name, x.total, x.items.length])).toEqual([['Meera', 305.64, 4], ['Arjuun', 310.64, 3], ['Sanjay', 310.64, 2]]);
		expect(p.people[1].items[0]).toEqual({ name: 'Simple Arabian Mandi (Spl) (Half)', share: 280, of: 560, kind: 'item' });
		expect(parseCashewSplit('hello')).toBeNull();
	});
	it('keeps every total and maps the lines', () => {
		const lines = [
			{ line: 1, description: 'Samplecheese Mandi (Special) (Quarter)', amount: 275 },
			{ line: 2, description: 'SIMPLE ARABIAN MANDI (SPL) (HALF)', amount: 560 },
			{ line: 3, description: 'Pepsi 750ml', amount: 170 },
			{ line: 4, description: 'Water', amount: 20 }
		];
		const d: any = cashewSplitToDetail(parseCashewSplit(TEXT), lines, 'Meera');
		expect(d.people).toEqual(['Arjuun', 'Sanjay']);
		expect(d.overrides).toEqual({ Arjuun: 310.64, Sanjay: 310.64 });
		const by: any = Object.fromEntries(d.items.map((i: any) => [i.line, i]));
		expect(by[1].people).toEqual(['You']);
		expect(by[2].values).toEqual({ Arjuun: 280, Sanjay: 280 });
		expect(by[3].values).toEqual({ You: 15.45, Arjuun: 15.45, Sanjay: 15.45 });
		expect([by[4].people, d.matched]).toEqual([['You'], 3]);
	});
	it('matches short names to the people list', () => {
		const people = ['A KIRAN DAVID', 'ARJUN S', 'MEERA V', 'VIVEK A R', 'Aadesh'];
		expect(matchPersonName('David', people)).toBe('A KIRAN DAVID');
		expect(matchPersonName('Arjuun', people)).toBe('ARJUN S');
		expect(matchPersonName('meera', people)).toBe('MEERA V');
		expect(matchPersonName('Vivek AR', people)).toBe('VIVEK A R');
		expect(matchPersonName('Zed', people)).toBe('');
	});
});

describe('colours and initials', () => {
	it('everyone in a split gets a different colour', () => {
		const order = ['You', 'MEERA V', 'ARJUN S', 'Sanjay', 'NIKHIL THOMAS MATHEW', 'Tharun', 'RIYA B JOHN', 'Zed', 'Kabir', 'A KIRAN DAVID', 'VIVEK A R'];
		expect(new Set(order.map((n) => splitColor(n, order))).size).toBe(order.length);
		expect(personInitials('aadesh k')).toBe('AK');
	});
});

// The same cases as the widget's BalanceLine tests (tests/test_split_shares_js.py).
describe('balanceLine', () => {
	const three = { people: ['You', 'A', 'B'], mode: 'percent', values: { You: 33.33, A: 33.33, B: 33.34 } };
	it('takes the rest from the others', () => {
		const r: any = balanceLine(three, 300, 'A', 50);
		expect([r.values, r.locked]).toEqual([{ You: 25, A: 50, B: 25 }, ['A']]);
	});
	it('keeps a value set by hand', () => {
		const r: any = balanceLine(balanceLine(three, 300, 'A', 50), 300, 'B', 30);
		expect([r.values, r.locked]).toEqual([{ You: 20, A: 50, B: 30 }, ['A', 'B']]);
	});
	it('takes from everyone when all were set by hand', () => {
		const t = { people: ['You', 'A'], mode: 'percent', values: { You: 40, A: 60 }, locked: ['You'] };
		expect((balanceLine(t, 100, 'A', 70) as any).values).toEqual({ You: 30, A: 70 });
	});
	it('keeps an amount within the line', () => {
		const t = { people: ['You', 'A', 'B'], mode: 'amount', values: { You: 10, A: 10, B: 10 } };
		expect((balanceLine(t, 30, 'A', 99) as any).values).toEqual({ You: 0, A: 30, B: 0 });
	});
	it('gives the rounding rest to the last', () => {
		const t = { people: ['You', 'A', 'B', 'C'], mode: 'amount', values: { You: 25, A: 25, B: 25, C: 25 } };
		const r: any = balanceLine(t, 100, 'You', 0);
		expect(r.values).toEqual({ You: 0, A: 33.33, B: 33.33, C: 33.34 });
		expect(lineRest(r, 100)).toBe(0);
	});
	it('turns even into shares, and shares move nothing else', () => {
		const r: any = balanceLine({ people: ['You', 'A'], mode: 'even' }, 100, 'A', 2);
		expect([r.mode, r.values]).toEqual(['shares', { You: 1, A: 2 }]);
		expect((balanceLine({ people: ['You', 'A'], mode: 'shares', values: { You: 1, A: 1 } }, 100, 'A', 3) as any).values).toEqual({ You: 1, A: 3 });
	});
	it('converts a mode keeping each one\'s rupees', () => {
		expect((convertLine({ people: ['You', 'A', 'B'], mode: 'even' }, 100, 'percent') as any).values).toEqual({ You: 33.33, A: 33.33, B: 33.34 });
		const t = { line: 4, people: ['You', 'A'], mode: 'amount', values: { You: 25, A: 75 } };
		expect((convertLine(t, 100, 'shares') as any).values).toEqual({ You: 1, A: 3 });
		expect((convertLine(t, 200, 'percent') as any).values).toEqual({ You: 25, A: 75 });
	});
	it('reports the rest', () => {
		expect(lineRest({ people: ['You', 'A'], mode: 'amount', values: { You: 25, A: 70 } }, 100)).toBe(5);
		expect(lineRest({ people: ['You'], mode: 'even' }, 100)).toBe(0);
	});
	describe('the new Cashew summary (bold names, tax lines)', () => {
		const NEW = `Summary
**Total**  •  ₹1,260
 - - - 
**t**  •  ₹319.53
Sauce: ₹14.29 / ₹57.14
Extra Chicken: ₹47.62 / ₹190.48
Loaded Fries With Chicken (Large): ₹247.62
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - 
**ben**  •  ₹224.29
Sauce: ₹14.29 / ₹57.14
Extra Chicken: ₹47.62 / ₹190.48
Bollywood Fries Small Combo (Ice Tea): ₹152.38 / ₹457.14
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - 
**anil**  •  ₹224.29
Sauce: ₹14.29 / ₹57.14
Extra Chicken: ₹47.62 / ₹190.48
Bollywood Fries Small Combo (Ice Tea): ₹152.38 / ₹457.14
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - 
**dev**  •  ₹224.29
Sauce: ₹14.29 / ₹57.14
Extra Chicken: ₹47.62 / ₹190.48
Bollywood Fries Small Combo (Ice Tea): ₹152.38 / ₹457.14
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - 
**Vikram**  •  ₹114.77
Loaded Fries With Chicken (Small): ₹104.77
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - 
**imran**  •  ₹152.86
Bolloywood Fries With Chicken (Small): ₹142.86
CGST@2.5 2.5%: ₹5.00 / ₹30.00
SGST@2.5 2.5%: ₹5.00 / ₹30.00
Round off: ₹0 / -₹0.01
 - - - `;
		const lines = [
			{ line: 1, description: 'Sauce', amount: 57.14 },
			{ line: 2, description: 'Extra Chicken', amount: 190.48 },
			{ line: 3, description: 'Loaded Fries With Chicken (Large)', amount: 247.62 },
			{ line: 4, description: 'Bollywood Fries Small Combo (Ice Tea)', amount: 457.14 },
			{ line: 5, description: 'Loaded Fries With Chicken (Small)', amount: 104.77 },
			{ line: 6, description: 'Bollywood Fries With Chicken (Small)', amount: 142.86 }
		];
		it('reads the total and the names without the bold marks', () => {
			const p: any = parseCashewSplit(NEW);
			expect(p.total).toBe(1260);
			expect(p.people.map((x: any) => x.name)).toEqual(['t', 'ben', 'anil', 'dev', 'Vikram', 'imran']);
			const ro = p.people[0].items.find((i: any) => i.name === 'Round off');
			expect([ro.of, ro.kind]).toEqual([-0.01, 'tax']);
			expect(p.people[0].items.find((i: any) => i.name.startsWith('CGST')).kind).toBe('tax');
			expect(p.people[0].items[2]).toMatchObject({ share: 247.62, of: 247.62, kind: 'item' });
		});
		it('matches every line, a misspelt one too, and never a tax line', () => {
			const d: any = cashewSplitToDetail(parseCashewSplit(NEW), lines, 't');
			expect(d.matched).toBe(6);
			expect(d.unmatched).toEqual([]);
			expect(d.fuzzy).toEqual({ 6: 'Bolloywood Fries With Chicken (Small)' });
			const by: any = Object.fromEntries(d.items.map((i: any) => [i.line, i]));
			expect(by[6].values).toEqual({ imran: 142.86 });
			expect(by[4].values).toEqual({ ben: 152.38, anil: 152.38, dev: 152.38 });
			expect(by[1].values).toEqual({ You: 14.29, ben: 14.29, anil: 14.29, dev: 14.29 });
			expect(Object.values(d.overrides).reduce((a: number, b: any) => a + b, 0) + 319.53).toBeCloseTo(1260, 1);
		});
		it('keeps sizes apart', () => {
			expect(itemNameFits('Loaded Fries With Chicken (Large)', 'Loaded Fries With Chicken (Small)')).toBe(0);
			expect(itemNameFits('Bolloywood Fries', 'Bollywood Fries')).toBe(1);
		});
	});
});
