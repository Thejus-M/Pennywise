<script lang="ts">
	// Where the month's money went, by category, against the usual month
	// (median of the 3 months before). Click a row to see its transactions.
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { categoryChanges, categorySpend, categoryUsual } from '#lib/insights.ts';
	import { press, glide } from '#lib/motion.ts';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';

	let { limit = 9 }: { limit?: number } = $props();
	const list = $derived(categorySpend(store.transactions, store.homeMonth));
	const usual = $derived(categoryUsual(store.transactions, store.homeMonth));
	const top = $derived(list.slice(0, limit));
	let tab = $state<'share' | 'changed'>('share');
	const changes = $derived(categoryChanges(list, usual).slice(0, limit));
	const rest = $derived(list.slice(limit).reduce((s, x) => s + x.amount, 0));
	const colorOf = (name: string) => store.categories.find((c: any) => c.name === name)?.color || 'var(--dim-4)';
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(n));
	function open(name: string) {
		store.showCategory(name, store.homeMonth);
		goto('/transactions');
	}
</script>

<section class="card" aria-labelledby="cat-title">
	<h2 class="card-title" id="cat-title">
		<span class="tabs" role="tablist" use:glide={{ active: 'button.on', bg: 'var(--fill-selected)', radius: '8px' }}>
			<button role="tab" aria-selected={tab === 'share'} class:on={tab === 'share'} use:press onclick={() => (tab = 'share')}>Categories</button>
			<button role="tab" aria-selected={tab === 'changed'} class:on={tab === 'changed'} use:press onclick={() => (tab = 'changed')}>Changed</button>
		</span>
		<span class="sub">vs usual {store.homeMonth.startsWith('FY-') ? 'year' : 'month'}</span>
	</h2>
	{#if tab === 'changed'}
		{#if changes.length === 0}
			<p class="empty">Nothing moved from the usual month yet.</p>
		{:else}
			<table class="tbl">
				<thead><tr><th>Category</th><th class="r">Now</th><th class="r">vs usual</th><th class="r">Change</th></tr></thead>
				<tbody>
					{#each changes as c (c.name)}
						<tr class="click" onclick={() => open(c.name)}>
							<td class="grow"><span class="cat"><CatAvatar category={c.name === 'Uncategorized' ? '' : c.name} amount={-1} size={20} /><span class="nm">{c.name}</span></span></td>
							<td class="r num">{r(c.amount)}</td>
							<td class="r num sub">{r(c.usual)}</td>
							<td class="r num chg" class:debit={c.change > 0} class:credit={c.change < 0}>{c.change > 0 ? '▲' : '▼'} {r(Math.abs(c.change))}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
	{:else if list.length === 0}
		<p class="empty">No spending this month yet.</p>
	{:else}
		<div class="stack grow-x" aria-hidden="true">
			{#each list as c (c.name)}<span style="flex: {c.share}; background: {colorOf(c.name)}"></span>{/each}
		</div>
		<table class="tbl">
			<thead><tr><th>Category</th><th class="r">Spent</th><th class="r">vs usual</th><th class="r">Share</th></tr></thead>
			<tbody>
				{#each top as c, i (c.name)}
					{@const u = usual.get(c.name) ?? 0}
					{@const diff = u > 0 ? (c.amount - u) / u : null}
					<tr class="click" onclick={() => open(c.name)}>
						<td class="grow"><span class="cat"><CatAvatar category={c.name === 'Uncategorized' ? '' : c.name} amount={-1} size={20} /><span class="nm">{c.name}</span></span></td>
						<td class="r num">{r(c.amount)}</td>
						<td class="r">
							{#if diff === null}<span class="sub">new</span>
							{:else}<span class:debit={diff > 0.15} class:credit={diff < -0.15} class="chg">{diff > 0 ? '+' : ''}{Math.round(diff * 100)}%</span>{/if}
						</td>
						<td class="r"><span class="share"><span class="bar-cell"><span style="--i: {i}; width: {Math.max(3, c.share * 100)}%; background: {colorOf(c.name)}"></span></span>{Math.round(c.share * 100)}%</span></td>
					</tr>
				{/each}
			</tbody>
		</table>
		{#if rest > 0}<p class="rest">Other categories <span class="num">{r(rest)}</span></p>{/if}
	{/if}
</section>

<style>
	.stack span {
		transition: flex-grow var(--t-xslow) var(--ease-spring);
	}
	.stack {
		display: flex;
		gap: 2px;
		height: 8px;
		border-radius: 4px;
		overflow: hidden;
		margin-bottom: 6px;
	}
	.cat {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}
	/* A long name ends in "…", not cut mid-letter (QA R1-10). */
	.nm {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.chg {
		font-size: 12px;
		font-weight: 600;
	}
	.share {
		display: inline-grid;
		grid-template-columns: 48px 32px;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		color: var(--dim-2);
	}
	@media (max-width: 899px) {
		.share {
			grid-template-columns: 32px;
		}
		.share .bar-cell {
			display: none;
		}
	}
	.sub {
		font-size: 12px;
		color: var(--dim-3);
		font-weight: 500;
	}
	.rest,
	.empty {
		margin: 6px 0 0;
		font-size: 12px;
		color: var(--dim-2);
	}
</style>
