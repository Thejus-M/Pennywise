// Per-device look settings: theme and text size, kept in localStorage.
import { load, save } from '#lib/api.ts';

export type Theme = 'system' | 'dark' | 'light';
export type Size = 's' | 'm' | 'l';

export function applyPrefs() {
	const root = document.documentElement;
	const theme = (load('pw.theme') as Theme) || 'system';
	const size = (load('pw.size') as Size) || 'm';
	if (theme === 'system') delete root.dataset.theme;
	else root.dataset.theme = theme;
	if (size === 'm') delete root.dataset.scale;
	else root.dataset.scale = size;
	const hide = hideMode();
	if (hide) root.dataset.hide = hide;
	else delete root.dataset.hide;
	const meta = document.querySelector('meta[name="theme-color"]');
	meta?.setAttribute('content', getComputedStyle(root).getPropertyValue('--bg').trim() || '#121212');
}

export function setPref(key: 'theme' | 'size', value: string) {
	save(`pw.${key}`, value);
	applyPrefs();
}

export function getPref(key: 'theme' | 'size'): string {
	return load(`pw.${key}`) || (key === 'theme' ? 'system' : 'm');
}

/**
 * Hide amounts (PS1), per device: '' shows everything, 'all' blurs every money figure, 'bal' blurs only
 * the bank balances (spending stays readable). An old saved '1' means 'all'.
 */
export type HideMode = '' | 'all' | 'bal';
export function parseHide(v: string | null | undefined): HideMode {
	return v === '1' || v === 'all' ? 'all' : v === 'bal' ? 'bal' : '';
}
export function hideMode(): HideMode {
	return parseHide(load('pw.hide'));
}
export function amountsHidden(): boolean {
	return hideMode() !== '';
}
/** Sets the mode; a mode other than off is also kept as the one H turns on next time. */
export function setHideMode(m: HideMode) {
	save('pw.hide', m);
	if (m) save('pw.hideLast', m);
	applyPrefs();
}
/** H and the quick toggles: off, or back on with the last mode used (all at first). Returns the new mode. */
export function toggleAmounts(): HideMode {
	const next: HideMode = hideMode() ? '' : parseHide(load('pw.hideLast')) || 'all';
	setHideMode(next);
	return next;
}
export const hideLabel = (m: HideMode) => (m === 'all' ? 'All amounts hidden' : m === 'bal' ? 'Bank balances hidden' : 'Amounts shown');

/** Theme change with the circle reveal from the control that was pressed
 *  (or from the centre). Plain swap under reduced motion. */
export function setThemeAnimated(value: string, from?: { clientX?: number; clientY?: number; currentTarget?: EventTarget | null } | null) {
	let x: number | undefined;
	let y: number | undefined;
	const el = from?.currentTarget as HTMLElement | null | undefined;
	if (el?.getBoundingClientRect) {
		const r = el.getBoundingClientRect();
		x = r.left + r.width / 2;
		y = r.top + r.height / 2;
	} else if (from?.clientX != null) {
		x = from.clientX;
		y = from.clientY;
	}
	import('#lib/motion.ts').then(({ revealTheme }) => revealTheme(() => setPref('theme', value), x, y));
}
