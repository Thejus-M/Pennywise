// Bill rows as the widget types them (item, qty, price), and the txdb
// commands that turn one version of a bill into another.

export type BillRow = { line?: number; d: string; q: string; p: string };
export type HeaderFields = { merchant: string; date: string; total: string };

/** Postel: "1.5k", "2l", "1,200", "₹ 60" → a number; "" or junk → null. */
export function parseAmount(text: string): number | null {
	const t = String(text ?? '').trim().toLowerCase().replace(/[₹,\s]/g, '').replace(/^rs\.?/, '');
	if (!t) return null;
	const m = /^(-?\d*\.?\d+)(k|l|lac|lakh|cr|crore)?$/.exec(t);
	if (!m) return null;
	const mult: Record<string, number> = { k: 1e3, l: 1e5, lac: 1e5, lakh: 1e5, cr: 1e7, crore: 1e7 };
	const n = Number(m[1]) * (m[2] ? mult[m[2]] : 1);
	return Number.isFinite(n) ? Math.round(n * 100) / 100 : null;
}

const clean = (s: string) => String(s ?? '').trim().replace(/\s+/g, ' ');

/** Rows with a name, as `name | qty | price` lines for `txdb note-bill`. */
export function billLines(rows: BillRow[]): string {
	const out: string[] = [];
	for (const r of rows) {
		const d = clean(String(r.d ?? '').replace(/\|/g, ' '));
		if (!d) continue;
		const q = parseAmount(r.q);
		const p = parseAmount(r.p);
		out.push(`${d} | ${q ?? ''} | ${p ?? ''}`);
	}
	return out.join('\n');
}

/** Sum of the prices of the rows that have a name. */
export function billSum(rows: BillRow[]): number {
	return Math.round(rows.reduce((s, r) => s + (clean(r.d) ? (parseAmount(r.p) ?? 0) : 0), 0) * 100) / 100;
}

/** At least one row has a name. */
export const billValid = (rows: BillRow[]) => rows.some((r) => clean(r.d) !== '');

const num = (v: unknown) => (v === null || v === undefined || v === '' ? '' : String(v));

/** Receipt items (from the snapshot) as editor rows. */
export function rowsFromItems(items: { line: number; description?: string; qty?: number | null; amount?: number | null }[]): BillRow[] {
	return (items ?? []).map((it) => ({ line: it.line, d: it.description ?? '', q: num(it.qty), p: num(it.amount) }));
}

/** The txdb commands that turn `before` into `after`: edits, then adds,
 *  then deletes (highest line first, so line numbers stay valid), then
 *  header fields, then a recalculation. */
export function receiptCommands(
	rid: string,
	before: BillRow[],
	after: BillRow[],
	headBefore: HeaderFields,
	headAfter: HeaderFields
): string[][] {
	const cmds: string[][] = [];
	const old = new Map(before.filter((r) => r.line != null).map((r) => [r.line!, r]));
	const kept = new Set<number>();
	for (const r of after) {
		const name = clean(r.d);
		if (r.line != null && old.has(r.line)) {
			if (!name) continue;
			kept.add(r.line);
			const o = old.get(r.line)!;
			if (name !== clean(o.d)) cmds.push(['receipt-edit-item', rid, String(r.line), 'description', name]);
			const q = parseAmount(r.q), oq = parseAmount(o.q);
			if (q !== oq) cmds.push(['receipt-edit-item', rid, String(r.line), 'qty', q == null ? '' : String(q)]);
			const p = parseAmount(r.p), op = parseAmount(o.p);
			if (p !== op) cmds.push(['receipt-edit-item', rid, String(r.line), 'amount', p == null ? '' : String(p)]);
		}
	}
	for (const r of after) {
		const name = clean(String(r.d ?? '').replace(/\|/g, ' '));
		if ((r.line == null || !old.has(r.line)) && name) {
			const q = parseAmount(r.q), p = parseAmount(r.p);
			cmds.push(['receipt-add-item', rid, name, q == null ? '' : String(q), '', '', p == null ? '' : String(p), '']);
		}
	}
	const gone = [...old.keys()].filter((l) => !kept.has(l)).sort((a, b) => b - a);
	for (const l of gone) cmds.push(['receipt-delete-item', rid, String(l)]);
	if (clean(headAfter.merchant) !== clean(headBefore.merchant)) cmds.push(['receipt-edit', rid, 'merchant', clean(headAfter.merchant)]);
	if (clean(headAfter.date) !== clean(headBefore.date)) cmds.push(['receipt-edit', rid, 'date', clean(headAfter.date)]);
	const t = parseAmount(headAfter.total), ot = parseAmount(headBefore.total);
	if (t !== ot && t != null) cmds.push(['receipt-edit', rid, 'total', String(t)]);
	if (cmds.length) cmds.push(['receipt-recalc', rid, 'verify']);
	return cmds;
}
