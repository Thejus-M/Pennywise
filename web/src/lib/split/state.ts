import * as M from '#lib/model/widget.js';
// The bill splitter's working state, as pure functions (the page only renders it).
// Same shape the widget saves as txn.split.detail: {people, items: [{line, people, mode, values}], overrides}.
// "You" is me. Every function returns a new draft; nothing is changed in place.
/* eslint-disable @typescript-eslint/no-explicit-any */
import { balanceLine, cashewSplitToDetail, convertLine, lineRest, splitShares, unlockLine } from './maths';

export type Mode = 'even' | 'percent' | 'amount' | 'shares';
export type Line = { line: number; description: string; amount: number; qty?: number | null; rate?: number | null; photo?: boolean };
// locked: the people whose value was set by hand on this line (the others follow, see maths.balanceLine).
export type Tick = { line: number; people: string[]; mode: Mode; values: Record<string, number>; locked?: string[] };
export type Draft = { people: string[]; items: Tick[]; overrides: Record<string, number> };

const r2 = (n: number) => Math.round(n * 100) / 100;
const everyone = (d: Draft) => ['You', ...d.people];

/** The bill's lines: the linked receipt's items, else one "Whole bill" line for the paid amount. */
export function billLines(receipt: any, paid: number): Line[] {
	const items = (receipt?.items ?? []).filter((i: any) => Number(i.amount) > 0);
	// the items' own GST goes back into each line (splitLinesWithTax): the tax rows are then only information
	if (items.length)
		return M.splitLinesWithTax(receipt, items.map((i: any) => ({ line: i.line, description: i.description || 'Item', amount: Number(i.amount), qty: i.qty, rate: i.rate, photo: !!i.photo })));
	return [{ line: 1, description: 'Whole bill', amount: Math.abs(paid) }];
}

/** The draft for a payment: its saved split, with a tick row for every line (a new line: everyone). */
export function load(split: any, lines: Line[]): Draft {
	const saved = split?.detail ?? null;
	const people: string[] = saved?.people ?? (split?.people ?? []).map((p: any) => p.person);
	const byLine: Record<number, any> = {};
	for (const t of saved?.items ?? []) byLine[t.line] = t;
	const all = ['You', ...people];
	return {
		people: [...people],
		overrides: { ...(saved?.overrides ?? {}) },
		items: lines.map((l) => {
			const t = byLine[l.line];
			return t
				? { line: l.line, people: [...(t.people ?? [])], mode: (t.mode ?? 'even') as Mode, values: { ...(t.values ?? t.percents ?? {}) }, locked: [...(t.locked ?? [])] }
				: { line: l.line, people: [...all], mode: 'even' as Mode, values: {} };
		})
	};
}

/** Someone joins: they are ticked on every line everyone shared until now. */
export function addPerson(d: Draft, name: string): Draft {
	name = name.trim();
	if (!name || name === 'You' || d.people.includes(name)) return d;
	const before = everyone(d);
	const all = (t: Tick) => before.every((n) => t.people.includes(n));
	return {
		...d,
		people: [...d.people, name],
		items: d.items.map((t) => (all(t) && t.mode === 'even' ? { ...t, people: [...t.people, name] } : t))
	};
}

export function removePerson(d: Draft, name: string): Draft {
	const drop = (o: Record<string, number>) => Object.fromEntries(Object.entries(o).filter(([k]) => k !== name));
	return {
		people: d.people.filter((n) => n !== name),
		overrides: drop(d.overrides),
		items: d.items.map((t) => ({ ...t, people: t.people.filter((n) => n !== name), values: drop(t.values), locked: (t.locked ?? []).filter((n) => n !== name) }))
	};
}

const tick = (d: Draft, line: number, f: (t: Tick) => Tick): Draft => ({ ...d, items: d.items.map((t) => (t.line === line ? f(t) : t)) });

/** Tick or untick one person on one line (keeps the line's mode; a new person starts at 0 / 1 share). */
export function toggle(d: Draft, line: number, name: string): Draft {
	return tick(d, line, (t) => {
		const on = t.people.includes(name);
		const values = { ...t.values };
		if (on) delete values[name];
		else if (t.mode === 'shares') values[name] = 1;
		else if (t.mode !== 'even') values[name] = 0;
		const locked = (t.locked ?? []).filter((n) => n !== name);
		const order = everyone(d);
		const people = on ? t.people.filter((n) => n !== name) : order.filter((n) => n === name || t.people.includes(n));
		return { ...t, people, values, locked };
	});
}

/** Every line: everyone (even), or all mine. */
export function setAll(d: Draft, who: 'everyone' | 'mine'): Draft {
	const people = who === 'everyone' ? everyone(d) : ['You'];
	return { ...d, items: d.items.map((t) => ({ ...t, people: [...people], mode: 'even', values: {}, locked: [] })) };
}

/** A new mode for a line; each person keeps the rupees they have (from even: an even split). */
export function setMode(d: Draft, line: number, amount: number, mode: Mode): Draft {
	return tick(d, line, (t) => ({ line: t.line, ...(convertLine(t, amount, mode) as any) }));
}

/**
 * One person's value on a line (a stepper step or a typed number). On a % or ₹ line the others not set
 * by hand move so the line still adds up (`amount` = the line's rupees); even becomes shares.
 */
export function setValue(d: Draft, line: number, name: string, v: number, amount = 0): Draft {
	return tick(d, line, (t) => ({ line: t.line, ...(balanceLine(t, amount, name, Math.max(0, Number(v) || 0)) as any) }));
}

/** A value back to following the others. */
export const unlock = (d: Draft, line: number, name: string): Draft => tick(d, line, (t) => unlockLine(t, name) as Tick);

/** What a % or ₹ line has not given yet (in % or ₹; negative = too much). */
export const rest = (t: Tick, amount: number): number => lineRest(t, amount);

/** The rest of a line to one person (their value grows by it, or shrinks when too much is given). */
export function giveRest(d: Draft, line: number, name: string, amount: number): Draft {
	return tick(d, line, (t) => {
		const v = Math.max(0, Math.round(((Number(t.values[name]) || 0) + lineRest(t, amount)) * 100) / 100);
		return { ...t, values: { ...t.values, [name]: v } };
	});
}

/** A typed total for one person (null = back to what the lines give). */
export function setOverride(d: Draft, name: string, v: number | null): Draft {
	const overrides = { ...d.overrides };
	if (v === null || !Number.isFinite(v)) delete overrides[name];
	else overrides[name] = r2(Math.max(0, v));
	return { ...d, overrides };
}
export const resetOverrides = (d: Draft): Draft => ({ ...d, overrides: {} });

/**
 * A Cashew Bill Splitter summary into the draft. `me` = the Cashew name that is me ("" = none);
 * `names` maps a Cashew name to the person it is here (missing or "" = keep the Cashew name).
 */
export function applyImport(parsed: any, me: string, names: Record<string, string>, lines: Line[]): { draft: Draft; matched: number; unmatched: string[]; fuzzy: Record<number, string> } {
	const d: any = cashewSplitToDetail(parsed, lines, me);
	const to = (n: string) => (n === 'You' ? 'You' : names[n] || n);
	const re = (o: Record<string, number>) => {
		const out: Record<string, number> = {};
		for (const [k, v] of Object.entries(o)) out[to(k)] = r2((out[to(k)] || 0) + Number(v));
		return out;
	};
	return {
		draft: {
			people: [...new Set<string>(d.people.map(to))],
			overrides: re(d.overrides),
			items: d.items.map((t: any) => ({ line: t.line, people: [...new Set<string>(t.people.map(to))], mode: t.mode, values: re(t.values) }))
		},
		matched: d.matched,
		unmatched: d.unmatched,
		fuzzy: d.fuzzy ?? {}
	};
}

/** What the split works out to (splitShares on this draft). */
export function work(d: Draft, lines: Line[], paid: number): any {
	return splitShares(lines.map((l) => ({ line: l.line, amount: l.amount })), d, Math.abs(paid));
}

/**
 * What Save sends: {people: [{person, amount}], detail} for `txn-split`, or {unsplit: true} when nobody
 * else pays anything. Null when it does not add up.
 */
export function savePayload(d: Draft, lines: Line[], paid: number): { unsplit: true } | { people: { person: string; amount: number }[]; detail: Draft } | null {
	const r = work(d, lines, paid);
	if (!r.ok) return null;
	const people = d.people.map((p) => ({ person: p, amount: r.shares[p] ?? 0 })).filter((p) => p.amount > 0);
	if (!people.length) return { unsplit: true };
	return { people, detail: d };
}

/** One person's rupees on one line (before tax and charges): even, %, shares or ₹. */
export function lineShareOf(tk: Tick, amount: number, n: string): number {
	if (!tk.people.includes(n)) return 0;
	if (tk.mode === 'amount') return Number(tk.values[n]) || 0;
	const w = (p: string) => (tk.mode === 'even' ? 1 : Math.max(0, Number(tk.values[p]) || 0));
	const tot = tk.people.reduce((a, p) => a + w(p), 0);
	return tot > 0 ? (amount * w(n)) / tot : 0;
}

/** Who has each line, with their ₹: [{name, amount}] in the order of `tk.people`. */
export function lineBreakdown(tk: Tick, amount: number): { name: string; amount: number }[] {
	return tk.people.map((n) => ({ name: n, amount: r2(lineShareOf(tk, amount, n)) }));
}

/** Per person: how many lines they are on, and their rupees from the lines (tax not included). */
export function personLines(d: Draft, lines: Line[]): Record<string, { count: number; amount: number }> {
	const out: Record<string, { count: number; amount: number }> = {};
	lines.forEach((l, i) => {
		const tk = d.items[i];
		if (!tk) return;
		for (const n of tk.people) {
			const o = (out[n] ??= { count: 0, amount: 0 });
			o.count++;
			o.amount = r2(o.amount + lineShareOf(tk, l.amount, n));
		}
	});
	return out;
}
