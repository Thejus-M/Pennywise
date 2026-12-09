<script lang="ts">
	// Phone feed: RECENT header, selection, search and filters, then the
	// virtual list scrolling with the page. FEATURES §6, §9, §12.
	import { goto } from '$app/navigation';
	import { store } from '#lib/store.svelte.ts';
	import FilterBar from './FilterBar.svelte';
	import TxnList from './TxnList.svelte';

	let { searchEl = $bindable() }: { searchEl?: HTMLInputElement } = $props();

	const shownIds = $derived(store.rows.filter((r: any) => !r.isTransfer).map((r: any) => r.id));
	const selectedIds = $derived(Object.keys(store.selected));
	function toggleSelection() {
		store.selectionMode = !store.selectionMode;
		if (!store.selectionMode) store.selected = {};
	}
	function selectAll() {
		const s: Record<string, boolean> = {};
		for (const id of shownIds) s[id] = true;
		store.selected = s;
	}
	const unsyncedPart = $derived(store.cashewTracks ? 'tosync' : 'untracked');
	const unsyncedOn = $derived(store.filter.tracked === unsyncedPart);
	function review(value: boolean) {
		store.setReviewed(selectedIds, value);
		store.selected = {};
	}
</script>

<section class="recent" aria-label="Recent transactions">
	<div class="head">
		<!-- a click on the title shows only the rows not synced yet (the To sync filter); again: all rows -->
		<h2><button class="title" aria-pressed={unsyncedOn} title={unsyncedOn ? 'Show all rows again' : 'Show only the rows not synced yet'}
			onclick={() => store.setFilterPart('tracked', unsyncedOn ? 'any' : unsyncedPart)}>Recent</button></h2>
		{#if unsyncedOn}<span class="only">showing only these</span>{/if}
		{#if store.refreshError}
			<span class="warn" title={store.refreshError}>not refreshed</span>
		{:else if store.toReview > 0}
			<button class="review" onclick={() => store.setFilterPart('tracked', store.filter.tracked === 'tosync' ? 'any' : 'tosync')}>
				{store.toReview} {store.cashewTracks ? 'not in Cashew yet' : 'to review'}
			</button>
			{#if !store.cashewTracks}<button class="review" onclick={() => { store.startReview(); goto('/transactions'); }}>Start review</button>{/if}
		{/if}
		<!-- old payments Cashew lacks (a new card or statement file): apart from "to sync", as in the widget -->
		{#if store.cashewTracks && store.oldCount > 0}
			<button class="review" aria-pressed={store.filter.tracked === 'old'}
				title={store.filter.tracked === 'old' ? 'Show all rows again'
					: `${store.oldCount} old payments Cashew does not have (first read over a month after their date). The sync does not send them on its own. Click to show only these`}
				onclick={() => store.setFilterPart('tracked', store.filter.tracked === 'old' ? 'any' : 'old')}>
				Old {store.oldCount}
			</button>
		{/if}
		<!-- always there with Cashew: a sync also pulls Cashew's latest data, even when nothing waits -->
		{#if store.cashewTracks}<button class="review" data-edit disabled={store.cashewSyncing !== null} onclick={() => store.cashewSync()}>{store.cashewSyncing !== null ? 'Syncing…' : 'Sync now'}</button>{/if}
		<span class="spacer"></span>
		<button class="icon" class:on={store.selectionMode} title={store.selectionMode ? 'Done selecting' : 'Select'} aria-pressed={store.selectionMode} onclick={toggleSelection}>
			<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12l5 5L20 6" /></svg>
			<span class="lbl">{store.selectionMode ? 'Done' : 'Select'}</span>
		</button>
	</div>

	{#if store.selectionMode}
		<div class="sel">
			<span>{selectedIds.length} selected</span>
			<button onclick={selectAll}>Select all</button>
			<button onclick={() => (store.selected = {})}>Clear</button>
			<span class="spacer"></span>
			{#if !store.cashewTracks}
				<button disabled={!selectedIds.length} onclick={() => review(true)}>Reviewed</button>
				<button disabled={!selectedIds.length} onclick={() => review(false)}>Not reviewed</button>
			{/if}
		</div>
	{/if}

	<FilterBar bind:searchEl />
	<TxnList rows={store.rows} />
</section>

<style>
	.recent {
		display: grid;
		gap: 12px;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 4px 4px 0;
	}
	h2 {
		margin: 0;
		font-size: 20px;
		font-weight: 600;
	}
	.title {
		all: unset;
		cursor: pointer;
		border-radius: 6px;
	}
	.title:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
	.title[aria-pressed='true'] {
		color: var(--accent-text);
	}
	.only {
		font-size: 12px;
		color: var(--text-dim, currentColor);
		opacity: 0.8;
	}
	.review {
		white-space: nowrap;
		padding: 4px 12px;
		border-radius: 12px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-size: 13px;
		font-weight: 600;
	}
	.review[aria-pressed='true'] {
		outline: 2px solid var(--accent-text);
		outline-offset: -2px;
	}
	.warn {
		font-size: 13px;
		color: var(--debit);
		font-weight: 600;
	}
	.spacer {
		flex: 1;
	}
	.icon {
		height: 44px;
		padding: 0 12px;
		border-radius: 16px;
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--dim-1);
		font-size: 14px;
		font-weight: 600;
	}
	.icon.on {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.icon svg {
		width: 20px;
		height: 20px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.sel {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 16px;
		padding: 12px 16px;
		border-radius: 16px;
		background: var(--surface);
		font-size: 14px;
	}
	.sel button {
		color: var(--accent-text);
		font-weight: 600;
		min-height: 36px;
	}
	.sel button:disabled {
		opacity: 0.4;
	}
</style>
