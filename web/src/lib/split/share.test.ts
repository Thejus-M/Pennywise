import { describe, expect, it } from 'vitest';
import { billExtras, personPart, shareModel, shareText } from './share';

const receipt = {
	items: [
		{ line: 1, description: 'Mandi', amount: 60 },
		{ line: 2, description: 'Pepsi', amount: 40 }
	],
	taxes: [{ rate: 5, cgst: 5, sgst: 5, igst: 0, cess: 0 }],
	fees: [{ label: 'Facilitation Fee', amount: 0, waived: true }]
};
const split = {
	myShare: 35,
	paid: 110,
	detail: { people: ['MEERA V'], items: [{ line: 1, people: ['You', 'MEERA V'] }, { line: 2, people: ['MEERA V'] }] },
	people: [{ person: 'MEERA V', share: 75, settled: false }]
};

describe('share', () => {
	const m = shareModel('LA SPICE', 'Wed, 25-Nov', split, receipt);
	it('shows tax and charges when the items do not add up, with the bill parts', () => {
		expect(m.extras).toBe(10);
		expect(billExtras(receipt)).toEqual([{ label: 'CGST 2.5%', amount: 5 }, { label: 'SGST 2.5%', amount: 5 }]);
		expect(m.sharing).toEqual(['You', 'MEERA V']);
		expect(m.extraEach).toBe(5);
	});
	it("one person's part adds up to their saved total", () => {
		const p = personPart(m, 'MEERA V');
		expect(p.lines).toEqual([{ description: 'Mandi', of: 60, n: 2, amount: 30 }, { description: 'Pepsi', of: 40, n: 1, amount: 40 }]);
		expect(p.lines.reduce((a, l) => a + l.amount, 0) + p.extra).toBe(p.total);
	});
	it('text for one person and for everyone', () => {
		expect(shareText(m, 'MEERA V')).toBe(
			"LA SPICE · Wed, 25-Nov\nBill ₹110\n\nMEERA V's part\n• Mandi (2 people): ₹30 of ₹60\n• Pepsi: ₹40\n• Tax and charges (2 people): ₹5 — CGST 2.5% ₹2.50, SGST 2.5% ₹2.50\n\nTotal: ₹75"
		);
		expect(shareText(m)).toBe(
			'LA SPICE · Wed, 25-Nov\nBill ₹110\n\nItems\n• Mandi ₹60 (2 people) — ₹30 each: Me, MEERA\n• Pepsi ₹40 — MEERA ₹40\n• Tax and charges ₹10 (2 people), ₹5 each — CGST 2.5% ₹5, SGST 2.5% ₹5\n\nTotals\nMe: ₹35\nMEERA V: ₹75\n\nStill to pay: ₹75'
		);
	});
});

describe('share before saving', () => {
	it('builds the model from an unsaved draft on a bill not linked yet', async () => {
		const S = await import('./state');
		const lines = S.billLines(receipt, 110);
		let d = S.load(null, lines);
		d = S.addPerson(d, 'MEERA V');
		d = S.setAll(d, 'everyone');
		const res: any = S.work(d, lines, 110);
		const pay: any = S.savePayload(d, lines, 110);
		expect(res.ok).toBe(true);
		const live = { paid: 110, myShare: res.mine, people: pay.people.map((p: any) => ({ person: p.person, share: p.amount, settled: false })), detail: d };
		const m = shareModel('Pant Project', 'Sun, 29-Nov', live, receipt);
		expect(m.people.map((p) => p.total)).toEqual([55, 55]);
		expect(shareText(m, 'MEERA V')).toContain('Total: ₹55');
	});
});

describe('saved split, no edits', () => {
	it('loads back to the same payload, so it is not shown as unsaved', async () => {
		const S = await import('./state');
		const lines = S.billLines(receipt, 110);
		let d = S.addPerson(S.load(null, lines), 'MEERA V');
		d = S.setAll(d, 'everyone');
		const pay: any = S.savePayload(d, lines, 110);
		const saved = { paid: 110, myShare: 55, people: pay.people.map((p: any) => ({ person: p.person, share: p.amount, settled: false })), detail: JSON.parse(JSON.stringify(pay.detail)) };
		const again = S.savePayload(S.load(saved, lines), lines, 110);
		expect(JSON.stringify(again)).toBe(JSON.stringify(pay));
	});
});
