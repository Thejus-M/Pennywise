// The month strip at the top of Transactions (like Cashew's): this month first, then every older month down to
// the oldest row, gaps filled. Each label is the short month name; the year is added on the first month and
// wherever the year changes (going back: "Dec 2025" after "Jan"), and on the selected month.

const NAMES = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const YM = /^\d{4}-(0[1-9]|1[0-2])$/;

export type StripMonth = { ym: string; label: string };

function prev(ym: string): string {
	const [y, m] = ym.split('-').map(Number);
	return m === 1 ? `${y - 1}-12` : `${y}-${String(m - 1).padStart(2, '0')}`;
}

export function monthStrip(dates: string[], today: string, selected = ''): StripMonth[] {
	const months = dates.map((d) => String(d ?? '').slice(0, 7)).filter((m) => YM.test(m));
	const now = String(today ?? '').slice(0, 7);
	if (YM.test(now)) months.push(now);
	if (!months.length) return [];
	let first = months[0];
	let last = months[0];
	for (const m of months) {
		if (m < first) first = m;
		if (m > last) last = m;
	}
	const out: StripMonth[] = [];
	for (let ym = last; ym >= first && out.length < 600; ym = prev(ym)) {
		const name = NAMES[Number(ym.slice(5)) - 1];
		const withYear = ym === last || ym.endsWith('-12') || ym === selected;
		out.push({ ym, label: withYear ? `${name} ${ym.slice(0, 4)}` : name });
	}
	return out;
}
