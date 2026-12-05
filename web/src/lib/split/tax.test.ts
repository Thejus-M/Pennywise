import { describe, expect, it } from 'vitest';
import * as M from '#lib/model/widget.js';
import { splitShares } from './maths';

// DEMO FRIES 12345: rates printed before 5% GST, CGST + SGST added; menu prices make 1260.
const bill = {
	taxes: [{ rate: 5, cgst: 30.00, sgst: 30.00 }], subtotal: 1200, printedTotal: 1260, roundOff: -0.01,
	items: [57.14, 190.48, 247.62, 457.14, 104.76, 142.86].map((amount, i) => ({ line: i + 1, amount }))
};
const ticks = { people: ['B', 'A', 'N', 'R', 'M'], items: [
	{ line: 1, people: ['You', 'B', 'A', 'N'] }, { line: 2, people: ['You', 'B', 'A', 'N'] }, { line: 3, people: ['You'] },
	{ line: 4, people: ['B', 'A', 'N'] }, { line: 5, people: ['R'] }, { line: 6, people: ['M'] }] };

describe('item tax goes into the items', () => {
	it('shares the bill at menu prices, not tax split equally', () => {
		const lines = M.splitLinesWithTax(bill, bill.items);
		const r = splitShares(lines, ticks, 1260);
		expect(r.shares).toEqual({ B: 225, A: 225, N: 225, R: 110, M: 150 });
		expect(r.mine).toBe(325);
	});
	it('leaves a bill without slab tax as printed', () => {
		const plain = { ...bill, taxes: [], tax: 0 };
		expect(M.splitLinesWithTax(plain, plain.items)).toBe(plain.items);
	});
});
