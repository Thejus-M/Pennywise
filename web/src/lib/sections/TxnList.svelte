<script lang="ts">
	import { replay } from '#lib/motion.ts';
	// The transaction list as one virtual list: day headers and rows, only
	// the visible ones in the DOM. With `scroller` it scrolls inside that
	// element (Transactions page); without it, with the page (phone feed).
	import { createVirtualizer, createWindowVirtualizer } from '@tanstack/svelte-virtual';
	import { get } from 'svelte/store';
	import { onMount } from 'svelte';
	import { store, M } from '#lib/store.svelte.ts';
	import TxnRow from './TxnRow.svelte';
	import TransferRow from './TransferRow.svelte';
	import PendingRow from './PendingRow.svelte';
	import { withPending } from '#lib/pending.ts';
	import Skeleton from '#lib/ui/Skeleton.svelte';

	let { rows: real, scroller }: { rows: any[]; scroller?: HTMLElement } = $props();
	// Payments Cashew has but the bank data does not yet, on their day (only in the unfiltered list).
	const rows = $derived(
		withPending(real, store.filterCount === 0 && !store.category && !store.filter?.q ? (store.snap?.bankPending ?? []) : [], (d: string) => M.dateGroupLabel(d, store.today))
	);

	let listEl = $state<HTMLDivElement>();
	// Motion: when the filter changes, the list settles into its new rows.
	let lastFilterKey = '';
	$effect(() => {
		const k = JSON.stringify(store.filter) + '|' + store.category + '|' + store.subcategory;
		if (lastFilterKey && k !== lastFilterKey) replay(listEl, 'refilter');
		lastFilterKey = k;
	});
	let margin = $state(0);

	const opts = {
		count: 0,
		estimateSize: () => (store.wide ? 46 : 68),
		overscan: 10,
		getItemKey: (i: number) => rows[i]?.id ?? i
	};
	// One store type for both modes; the two virtualizers share the API used here.
	type V = import('svelte/store').Readable<{
		options: any;
		setOptions: (o: any) => void;
		measureElement: (el: Element | null) => void;
		getTotalSize: () => number;
		getVirtualItems: () => { key: string | number | bigint; index: number; start: number }[];
	}>;
	// The mode is fixed for the life of the list (the page passes a stable scroller).
	// svelte-ignore state_referenced_locally
	const virtualizer = (
		scroller
			? createVirtualizer<HTMLElement, HTMLDivElement>({ ...opts, getScrollElement: () => scroller ?? null })
			: createWindowVirtualizer<HTMLDivElement>(opts)
	) as unknown as V;

	// get(): reading $virtualizer inside this effect would subscribe it to
	// the store that setOptions updates (an endless loop).
	$effect(() => {
		const count = rows.length;
		const scrollMargin = scroller ? 0 : margin;
		const list = rows;
		get(virtualizer).setOptions({ ...get(virtualizer).options, count, scrollMargin, getItemKey: (i: number) => list[i]?.id ?? i });
	});

	// Page-scroll mode: where the list starts. Measured again (at most once a
	// frame) when the page size changes, on scroll and on window resize, so
	// a status line or a panel opening above the list cannot shift the rows
	// (QA R1-2). Setting the same value again is a no-op, and scrollMargin
	// does not change the list's own height, so this cannot loop.
	onMount(() => {
		if (scroller) return;
		let frame = 0;
		const update = () => {
			frame = 0;
			if (!listEl) return;
			const m = Math.round(listEl.getBoundingClientRect().top + window.scrollY);
			if (m !== margin) margin = m;
		};
		const soon = () => {
			if (!frame) frame = requestAnimationFrame(update);
		};
		update();
		const ro = new ResizeObserver(soon);
		ro.observe(document.body);
		if (listEl?.parentElement) ro.observe(listEl.parentElement);
		window.addEventListener('scroll', soon, { passive: true });
		window.addEventListener('resize', soon);
		return () => {
			cancelAnimationFrame(frame);
			ro.disconnect();
			window.removeEventListener('scroll', soon);
			window.removeEventListener('resize', soon);
		};
	});

	// TanStack observes each row's size itself once it has measured it.
	function measure(node: HTMLDivElement) {
		get(virtualizer).measureElement(node);
	}

	const money = (n: number, cur: string) =>
		(n < 0 ? '-' : n > 0 ? '+' : '') + M.currencySymbol(cur || 'INR') + M.formatGrouped(Math.abs(n));
</script>

<div class="list" bind:this={listEl} style="height: {$virtualizer.getTotalSize()}px">
	{#each $virtualizer.getVirtualItems() as item (item.key)}
		{@const r = rows[item.index]}
		{#if r}
			<div
				class="item"
				data-index={item.index}
				use:measure
				style="transform: translateY({item.start - (scroller ? 0 : $virtualizer.options.scrollMargin)}px)"
			>
				{#if r.sectionFirst}
					<div class="day">
						<span>{r.sectionLabel}</span>
						{#if Math.round(r.sectionTotal * 100) !== 0}<span class="num">{money(r.sectionTotal, r.sectionCurrency)}</span>{/if}
					</div>
				{/if}
				{#if r.isPending}<PendingRow p={r} />{:else if r.isTransfer}<TransferRow x={r} />{:else}<TxnRow t={r} />{/if}
			</div>
		{/if}
	{/each}
</div>

{#if !store.snap && store.refreshError}
	<div class="empty" role="alert">
		<p class="e-title">Transactions did not load</p>
		<p>{store.refreshError}</p>
		<button class="btn" onclick={() => store.refresh()}>Try again</button>
	</div>
{:else if !store.snap}
	<Skeleton kind="rows" rows={10} />
{:else if store.partial}
	<p class="empty more" role="status">Loading older rows</p>
{/if}
{#if store.snap && !store.loading && rows.length === 0 && !store.partial}
	{#if store.transactions.length === 0}
		<div class="empty">
			<p class="e-title">No transactions yet</p>
			<p>Fetch a bank to bring in its rows.</p>
		</div>
	{:else}
		<div class="empty">
			<p class="e-title">No rows match these filters</p>
			<button class="btn" onclick={() => store.clearFilters()}>Clear all filters</button>
		</div>
	{/if}
{/if}

<style>
	.list {
		position: relative;
		width: 100%;
	}
	.item {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		padding-bottom: 2px;
	}
	.day {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: var(--s-3);
		padding: var(--s-4) var(--s-3) var(--s-1);
		font-size: var(--t-label);
		font-weight: 700;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--dim-3);
	}
	.day .num {
		font-size: var(--t-xs);
		letter-spacing: 0;
		text-transform: none;
		color: var(--dim-2);
	}
	.empty {
		display: grid;
		justify-items: center;
		gap: var(--s-2);
		margin: 0;
		padding: var(--s-10) var(--s-4);
		text-align: center;
		font-size: var(--t-sm);
		color: var(--dim-2);
	}
	.empty p {
		margin: 0;
	}
	.empty .e-title {
		font-size: var(--t-md);
		font-weight: 750;
		color: var(--fg);
	}
	.empty .btn {
		margin-top: var(--s-2);
	}
	.empty.more {
		padding: var(--s-4);
	}
</style>
