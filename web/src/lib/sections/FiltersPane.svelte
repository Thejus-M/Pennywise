<script lang="ts">
	import { fyOf, periodRange } from '#lib/insights.ts';
	import Icon from '#lib/ui/Icon.svelte';
	// Permanent filter panel for the Transactions page (big screens).
	import { store, M } from '#lib/store.svelte.ts';
	import CategoryFilter from './CategoryFilter.svelte';
	import AccountStrip from './AccountStrip.svelte';
	import ShowFilters from './ShowFilters.svelte';
	import AmountFilter from './AmountFilter.svelte';

	const f = $derived(store.filter);
	const monthLabel = $derived(
		f.month === '30d' ? 'Last 30 days' : f.month ? M.monthLabel(f.month) : f.from ? M.formatDate(f.from) + (f.to && f.to !== f.from ? ' to ' + M.formatDate(f.to) : '') : 'All time'
	);
	function stepMonth(d: number) {
		const b = store.filterBounds;
		const cur = f.month && f.month !== '30d' ? f.month : store.today.slice(0, 7);
		const next = M.shiftMonth(cur, d);
		if (b?.firstMonth && next < b.firstMonth) return;
		if (b?.lastMonth && next > b.lastMonth) return;
		store.setFilterPart('month', next);
	}
	let showAllCats = $state(false);
</script>

<aside class="pane" aria-label="Filters">
	<div class="head">
		<h2>Filters</h2>
		{#if store.filterChips.length > 0 || store.category}<button class="link" onclick={() => store.clearFilters()}>Clear all</button>{/if}
	</div>

	<div class="group">
		<h3>Date</h3>
		<div class="stepper">
			<button aria-label="Previous month" onclick={() => stepMonth(-1)}><Icon name="left" /></button>
			<span>{monthLabel}</span>
			<button aria-label="Next month" onclick={() => stepMonth(1)}><Icon name="right" /></button>
		</div>
		<div class="seg">
			<button class:on={!f.month && !f.from} onclick={() => store.setFilterPart('month', '')}>All</button>
			<button class:on={f.month === store.today.slice(0, 7)} onclick={() => store.setFilterPart('month', store.today.slice(0, 7))}>This month</button>
			<button class:on={f.month === '30d'} onclick={() => store.setFilterPart('month', '30d')}>30 days</button>
			<button class:on={!f.month && f.from === periodRange(fyOf(store.today))[0] && f.to === periodRange(fyOf(store.today))[1]} title="April to March" onclick={() => store.showFy(fyOf(store.today))}>This FY</button>
		</div>
	</div>

	<div class="group">
		<h3>Show</h3>
		<ShowFilters />
	</div>

	<div class="group">
		<h3>Accounts</h3>
		<AccountStrip />
	</div>

	<div class="group">
		<h3>Amount</h3>
		<AmountFilter />
	</div>

	<div class="group">
		<div class="gh">
			<h3>Category</h3>
			<button class="link small" aria-expanded={showAllCats} onclick={() => (showAllCats = !showAllCats)}>{showAllCats ? 'Collapse' : 'Show all'}</button>
		</div>
		<CategoryFilter bind:showAll={showAllCats} />
	</div>
</aside>

<style>
	.pane {
		min-width: 0;
		width: 100%;
		display: grid;
		gap: 14px;
		align-content: start;
		padding: 4px 4px 32px;
	}
	.group {
		min-width: 0;
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	h2 {
		margin: 0;
		font-size: var(--t-lg);
	}
	h3 {
		margin: 0 0 6px;
		font-size: 12px;
		font-weight: 600;
		color: var(--dim-3);
	}
	.link {
		color: var(--accent-text);
		font-weight: 700;
		font-size: 13px;
	}
	.seg {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.seg {
		display: inline-flex;
		gap: 2px;
		padding: 2px;
		border-radius: 10px;
		background: var(--chip);
	}
	.seg button {
		height: 28px;
		padding: 0 10px;
		border-radius: 8px;
		font-size: 12px;
		font-weight: 600;
		color: var(--dim-1);
	}
	.seg button:hover {
		background: var(--fill-hover);
	}
	.seg button.on {
		background: var(--surface);
		color: var(--fg);
		box-shadow: 0 1px 2px rgb(0 0 0 / 0.25);
	}
	.gh {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
	}
	.link.small {
		font-size: 12px;
	}
	.stepper {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 8px;
		padding: 4px;
		border-radius: 14px;
		background: var(--surface);
		font-weight: 650;
	}
	.stepper button {
		display: inline-grid;
		place-items: center;
		width: 32px;
		height: 32px;
		border-radius: 10px;
		font-size: 20px;
	}
	.stepper button:hover {
		background: var(--fill-hover);
	}
</style>
