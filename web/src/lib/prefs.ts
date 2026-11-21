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
	if (load('pw.hide') === '1') root.dataset.hide = '';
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

/** Hide amounts (PS1): blurs every money figure on this device. */
export function amountsHidden(): boolean {
	return load('pw.hide') === '1';
}
export function toggleAmounts(): boolean {
	const on = !amountsHidden();
	save('pw.hide', on ? '1' : '');
	applyPrefs();
	return on;
}
