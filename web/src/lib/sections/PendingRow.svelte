<script lang="ts">
	// A payment Cashew already has (a recurring series it marks paid) on a day after the bank's last
	// fetch: the real row is not loaded yet. Dim, read only, and never counted in a total.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { M, store } from '#lib/store.svelte.ts';
	let { p }: { p: any } = $props();
	const since = $derived(p.fetchedUntil ? M.formatShortDate(p.fetchedUntil) : 'a while');
	const tip = $derived(`Cashew has this payment on ${M.formatShortDate(p.date)}. ${p.account} was last refreshed on ${since}, so the bank row is not loaded yet. Fetch ${p.account} to load it.`);
</script>

<div class="pend" class:compact={store.wide} title={tip} role="note" aria-label="Not in the bank data yet: {p.title}">
	<span class="ic" aria-hidden="true">⟳</span>
	<span class="l">
		<span class="nm">{p.title}</span>
		<span class="meta">{p.account} not refreshed since {since} · in Cashew</span>
	</span>
	<span class="a">−₹{M.formatGrouped(Math.abs(Math.round(p.amount)))}</span>
</div>

<style>
	/* Same grid as TxnRow: icon box, name and meta, amount on the right. Pending shows in the icon's
	   dashed ring and the muted text, not in a box around the row. */
	.pend { display: flex; align-items: center; gap: 12px; min-height: 60px; padding: 8px 12px; border-radius: 16px; color: var(--dim-1); cursor: help; }
	.pend.compact { min-height: 44px; padding: 4px 12px; border-radius: 8px; }
	.ic { flex: none; display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; border: 1px dashed var(--pending); color: var(--pending); font-size: 16px; }
	.compact .ic { width: 32px; height: 32px; }
	.l { flex: 1; display: grid; min-width: 0; }
	.nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 600; }
	.compact .nm { font-size: 14px; }
	.meta { color: var(--pending); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.a { flex: none; font-family: var(--mono); font-size: 15px; font-weight: 600; color: var(--dim-2); font-variant-numeric: tabular-nums; white-space: nowrap; }
	.compact .a { font-size: 14px; min-width: 96px; text-align: right; }
</style>
