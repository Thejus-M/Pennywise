<script lang="ts">
	// The transaction list as one virtual list: day headers and rows, only
	// the visible ones in the DOM. With `scroller` it scrolls inside that
	// element (Transactions page); without it, with the page (phone feed).
	import { createVirtualizer, createWindowVirtualizer } from '@tanstack/svelte-virtual';
	import { get } from 'svelte/store';
	import { onMount } from 'svelte';
	import { store, M } from '#lib/store.svelte.ts';
	import TxnRow from './TxnRow.svelte';
	import TransferRow from './TransferRow.svelte';
	import Skeleton from '#lib/ui/Skeleton.svelte';

	let { rows, scroller }: { rows: any[]; scroller?: HTMLElement } = $props();

	let listEl = $state<HTMLDivElement>();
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

	// Page-scroll mode: where the list starts. Read on mount and on window
	// resize only; never from the list's own size (that loops).
	onMount(() => {
		if (scroller) return;
		const update = () => {
			if (!listEl) return;
			const m = Math.round(listEl.getBoundingClientRect().top + window.scrollY);
			if (m !== margin) margin = m;
		};
		update();
		const t = setInterval(update, 1000);
		window.addEventListener('resize', update);
		return () => {
			clearInterval(t);
			window.removeEventListener('resize', update);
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
				{#if r.isTransfer}<TransferRow x={r} />{:else}<TxnRow t={r} />{/if}
			</div>
		{/if}
	{/each}
</div>

{#if !store.snap}
	<Skeleton kind="rows" rows={10} />
{:else if store.partial}
	<p class="empty">Loading older rows…</p>
{/if}
{#if store.snap && !store.loading && rows.length === 0 && !store.partial}
	{#if store.transactions.length === 0}
		<p class="empty">No transactions yet. Fetch a bank to start.</p>
	{:else}
		<p class="empty">
			Nothing matches these filters.
			<button class="link" onclick={() => store.clearFilters()}>Clear all</button>
		</p>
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
		gap: 12px;
		padding: 14px 10px 4px;
		font-size: 12px;
		font-weight: 650;
		color: var(--dim-2);
	}
	.empty {
		margin: 0;
		padding: 32px 12px;
		text-align: center;
		color: var(--dim-2);
	}
	.link {
		color: var(--accent-text);
		font-weight: 700;
	}
</style>
