// The "to sync" rule lives in one place, the widget's Model.js (M.isToSync), so penniwise and the widget
// always show the same count (2026-12-09: penniwise and the widget counted different rows).
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as M from '#lib/model/widget.js';

const row = (o: Record<string, unknown>) => ({ id: 'x', date: '2026-07-01', tracked: false, ...o });

describe('to sync', () => {
	it('an untracked row is to sync whatever its age: two states only', () => {
		const late = row({ id: 'late', firstSeen: '2026-12-09' });
		const fresh = row({ id: 'new', date: '2026-12-08', firstSeen: '2026-12-08' });
		expect(M.toSyncIdsOf([late, fresh])).toEqual({ late: true, new: true });
	});

	it('keeps a tracked row Cashew lost or that changed', () => {
		expect(M.isToSync(row({ tracked: true, cashewMissing: true, firstSeen: '2026-12-09' }))).toBe(true);
		expect(M.isToSync(row({ tracked: true, cashewEdited: 'send' }))).toBe(true);
		expect(M.isToSync(row({ tracked: true }))).toBe(false);
		expect(M.isToSync(row({ accountClosed: true }))).toBe(false);
	});

	it('the store takes the rule from the model and never writes its own', () => {
		const src = readFileSync(fileURLToPath(new URL('./store.svelte.ts', import.meta.url)), 'utf8');
		expect(src).toContain('M.toSyncIdsOf(');
		expect(src).not.toMatch(/!t\.tracked \|\| t\.cashewMissing/);
	});
});
