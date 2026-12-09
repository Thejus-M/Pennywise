// The month strip at the top of Transactions (like Cashew's): every month from the oldest row to the newest
// month (or this month, if later), gaps filled, old to new. Each month's label is its short name; the year is
// added on January, on the first month and on the selected one, so the strip stays short and the year clear.

const NAMES = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const YM = /^\d{4}-(0[1-9]|1[0-2])$/;

export type StripMonth = { ym: string; label: string };

function next(ym: string): string {
	const [y, m] = ym.split('-').map(Number);
	return m === 12 ? `${y + 1}-01` : `${y}-${String(m + 1).padStart(2, '0')}`;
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
	for (let ym = first; ym <= last && out.length < 600; ym = next(ym)) {
		const name = NAMES[Number(ym.slice(5)) - 1];
		const withYear = ym === first || ym.endsWith('-01') || ym === selected;
		out.push({ ym, label: withYear ? `${name} ${ym.slice(0, 4)}` : name });
	}
	return out;
}
