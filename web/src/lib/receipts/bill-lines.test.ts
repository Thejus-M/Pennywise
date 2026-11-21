import { describe, expect, it } from 'vitest';
import { billLines, billSum, billValid, parseAmount, receiptCommands, rowsFromItems } from './bill-lines';

describe('bill lines', () => {
	it('parses amounts liberally', () => {
		expect(parseAmount('1.5k')).toBe(1500);
		expect(parseAmount('₹ 1,200')).toBe(1200);
		expect(parseAmount('2l')).toBe(200000);
		expect(parseAmount('abc')).toBe(null);
		expect(parseAmount('')).toBe(null);
	});
	it('builds widget lines', () => {
		const rows = [
			{ d: ' Milk  ', q: '2', p: '60' },
			{ d: '', q: '1', p: '99' },
			{ d: 'A | B', q: '', p: '1.5k' }
		];
		expect(billLines(rows)).toBe('Milk | 2 | 60\nA B |  | 1500');
		expect(billSum(rows)).toBe(1560);
		expect(billValid(rows)).toBe(true);
		expect(billValid([{ d: ' ', q: '', p: '' }])).toBe(false);
	});
	it('turns one bill into another with ordered commands', () => {
		const before = rowsFromItems([
			{ line: 1, description: 'Milk', qty: 1, amount: 60 },
			{ line: 2, description: 'Bread', qty: null, amount: 45 },
			{ line: 3, description: 'Eggs', qty: 6, amount: 42 }
		]);
		const after = [
			{ line: 1, d: 'Milk', q: '2', p: '120' },
			{ line: 3, d: 'Eggs', q: '6', p: '42' },
			{ d: 'Butter', q: '', p: '55' }
		];
		const cmds = receiptCommands('rcpt-1', before, after, { merchant: 'Shop', date: '2026-11-20', total: '147' }, { merchant: 'Shop', date: '2026-11-20', total: '217' });
		expect(cmds).toEqual([
			['receipt-edit-item', 'rcpt-1', '1', 'qty', '2'],
			['receipt-edit-item', 'rcpt-1', '1', 'amount', '120'],
			['receipt-add-item', 'rcpt-1', 'Butter', '', '', '', '55', ''],
			['receipt-delete-item', 'rcpt-1', '2'],
			['receipt-edit', 'rcpt-1', 'total', '217'],
			['receipt-recalc', 'rcpt-1', 'verify']
		]);
	});
	it('no change, no commands', () => {
		const rows = rowsFromItems([{ line: 1, description: 'Tea', qty: 1, amount: 20 }]);
		const h = { merchant: 'X', date: '', total: '20' };
		expect(receiptCommands('r', rows, rows, h, h)).toEqual([]);
	});
});
