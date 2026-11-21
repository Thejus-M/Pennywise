<script lang="ts">
	import { fyOf, periodRange } from '#lib/insights.ts';
	import Icon from '#lib/ui/Icon.svelte';
	// Permanent filter panel for the Transactions page (big screens).
	import { store, M } from '#lib/store.svelte.ts';
	import BankMark from '#lib/ui/BankMark.svelte';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';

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
	const cats = $derived.by(() => {
		const n = new Map<string, number>();
		for (const t of store.transactions) {
			const k = t.category || 'Uncategorized';
			n.set(k, (n.get(k) ?? 0) + 1);
		}
		return [...n.entries()].sort((a, b) => b[1] - a[1]);
	});
	let more = $state(false);
	let minText = $state('');
	let maxText = $state('');
	const opt = (part: string, value: string, label: string) => ({ part, value, label });
	// The common filters first; the rest behind "More filters" (Hick's law).
	const groups = [
		{ title: 'Direction', items: [opt('dir', 'any', 'All'), opt('dir', 'out', 'Out'), opt('dir', 'in', 'In')] },
		{ title: 'Review', items: [opt('tracked', 'any', 'All'), opt('tracked', 'untracked', 'To review'), opt('tracked', 'tracked', 'Reviewed')] }
	];
	const moreGroups = [
		{ title: 'Transfers', items: [opt('transfers', 'any', 'Show'), opt('transfers', 'hide', 'Hide'), opt('transfers', 'only', 'Only')] },
		{ title: 'Status', items: [opt('pending', 'any', 'All'), opt('pending', 'only', 'Pending'), opt('pending', 'hide', 'Settled')] }
	];
	const moreActive = $derived(
		(f.transfers ?? 'any') !== 'any' || (f.pending ?? 'any') !== 'any' || f.min != null || f.max != null || f.accounts.length > 0
	);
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

	{#each groups as g (g.title)}
		<div class="group">
			<h3>{g.title}</h3>
			<div class="seg">
				{#each g.items as it (it.value)}
					<button class:on={(f[it.part] ?? 'any') === it.value} onclick={() => store.setFilterPart(it.part, it.value)}>{it.label}</button>
				{/each}
			</div>
		</div>
	{/each}

	<button class="more" aria-expanded={more || moreActive} onclick={() => (more = !more)}>
		<span>More filters{#if moreActive}<span class="on-dot"></span>{/if}</span>
		<Icon name={more || moreActive ? 'up' : 'down'} size={14} />
	</button>
	{#if more || moreActive}
		{#each moreGroups as g (g.title)}
			<div class="group">
				<h3>{g.title}</h3>
				<div class="seg">
					{#each g.items as it (it.value)}
						<button class:on={(f[it.part] ?? 'any') === it.value} onclick={() => store.setFilterPart(it.part, it.value)}>{it.label}</button>
					{/each}
				</div>
			</div>
		{/each}
		<div class="group">
			<h3>Accounts</h3>
			{#each store.accountOptions as a (a.key)}
				<label class="check">
					<input type="checkbox" checked={f.accounts.includes(a.key)} onchange={() => store.toggleAccount(a.key)} />
					<BankMark bank={a.bank} size={13} />
					<span>{a.label}</span>
				</label>
			{/each}
	</div>

			<div class="group">
			<h3>Amount</h3>
				<div class="amounts">
				<input placeholder="Min" inputmode="decimal" bind:value={minText} onchange={() => store.setFilterPart('min', M.parseAmountInput(minText))} />
				<input placeholder="Max" inputmode="decimal" bind:value={maxText} onchange={() => store.setFilterPart('max', M.parseAmountInput(maxText))} />
			</div>
			<span class="hint">1.5k · 2l · 1cr</span>
	</div>
	{/if}

	<div class="group">
		<h3>Category</h3>
		<button class="cat" class:on={!store.category} onclick={() => (store.category = '')}><span class="ph" aria-hidden="true"></span><span class="cname">All categories</span></button>
		{#each cats as [name, n] (name)}
			<button class="cat" class:on={store.category === name} onclick={() => (store.category = store.category === name ? '' : name)}>
				<CatAvatar category={name === 'Uncategorized' ? '' : name} amount={-1} size={26} />
				<span class="cname">{name}</span>
				<span class="n">{n}</span>
			</button>
		{/each}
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
	.more {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: 32px;
		padding: 0 10px;
		border-radius: 10px;
		font-size: 13px;
		font-weight: 600;
		color: var(--dim-1);
		background: var(--chip);
	}
	.more:hover {
		background: var(--chip-hover);
	}
	.on-dot {
		display: inline-block;
		width: 6px;
		height: 6px;
		margin-left: 6px;
		border-radius: 50%;
		background: var(--accent);
		vertical-align: 2px;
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
	.check {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 6px 4px;
		font-size: 14px;
		cursor: pointer;
	}
	.check input {
		accent-color: var(--accent);
		width: 16px;
		height: 16px;
	}
	.amounts {
		display: flex;
		gap: 8px;
	}
	.amounts input {
		min-width: 0;
		width: 0;
		flex: 1;
		height: 38px;
		padding: 0 12px;
		border-radius: 12px;
		background: var(--surface);
		border: 1px solid transparent;
	}
	.amounts input:focus {
		border-color: var(--accent);
	}
	.hint {
		font-size: 12px;
		color: var(--dim-3);
	}
	.cat {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 5px 6px;
		border-radius: 12px;
		font-size: 14px;
		text-align: left;
	}
	.cat:hover {
		background: var(--fill-hover);
	}
	.cat.on {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.ph {
		width: 26px;
		flex: none;
	}
	.cname {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.n {
		font-size: 12px;
		color: var(--dim-3);
	}
</style>
