<script lang="ts">
	import { popIn, quintOut } from '#lib/motion.ts';
	import { flip } from 'svelte/animate';
	import CategoryFilter from './CategoryFilter.svelte';
	import Icon from '#lib/ui/Icon.svelte';
	import { untrack } from 'svelte';
	// Search + Filter toggle, the active-chip row, and the filter panel.
	// FEATURES §9 (Tracked reads Reviewed for normal users, ROADMAP 2.2).
	import { store, M } from '#lib/store.svelte.ts';
	import Chip from '#lib/ui/Chip.svelte';
	import BankMark from '#lib/ui/BankMark.svelte';

	// showCount: false where the page prints the row count itself (QA R2-2).
	let { searchEl = $bindable(), showCount = true }: { searchEl?: HTMLInputElement; showCount?: boolean } = $props();

	let q = $state(store.filter.q ?? '');
	let timer: ReturnType<typeof setTimeout> | undefined;
	function onSearch() {
		clearTimeout(timer);
		timer = setTimeout(() => {
			timer = undefined;
			store.setFilterPart('q', q);
		}, 150);
	}
	// The search text can change from outside (a link with ?q=, Clear all).
	// Follow it, except while a typed change is still waiting to go in.
	$effect(() => {
		const fq = store.filter.q ?? '';
		untrack(() => {
			if (timer === undefined && fq !== q) q = fq;
		});
	});
	let panelOpen = $state(false);
	const active = $derived(store.filterCount);

	let minText = $state('');
	let maxText = $state('');
	$effect(() => {
		minText = store.filter.min == null ? '' : String(store.filter.min);
		maxText = store.filter.max == null ? '' : String(store.filter.max);
	});
	function setAmount(part: 'min' | 'max', text: string) {
		const v = M.parseAmountInput(text);
		store.setFilterPart(part, v);
	}
	function wheel(part: 'min' | 'max', e: WheelEvent) {
		e.preventDefault();
		const step = e.shiftKey ? 1000 : 100;
		const cur = Number(store.filter[part] ?? 0);
		const next = Math.max(0, cur + (e.deltaY < 0 ? step : -step));
		store.setFilterPart(part, next === 0 && part === 'min' ? null : next);
	}

	const monthLabel = $derived(
		store.filter.month === '30d' ? 'Last 30 days' : store.filter.month ? M.monthLabel(store.filter.month) : 'All months'
	);
	function stepMonth(d: number) {
		const b = store.filterBounds;
		const cur = store.filter.month && store.filter.month !== '30d' ? store.filter.month : store.today.slice(0, 7);
		const next = M.shiftMonth(cur, d);
		if (b?.firstMonth && next < b.firstMonth) return;
		if (b?.lastMonth && next > b.lastMonth) return;
		store.setFilterPart('month', next);
	}
	const thisMonth = $derived(store.today.slice(0, 7));

	const reviewedLabel = $derived(
		store.filter.tracked === 'tracked' ? 'Reviewed' : store.filter.tracked === 'untracked' ? 'Not reviewed' : 'Reviewed'
	);
	const chipText = (c: any) =>
		String(c.label ?? c.text ?? '')
			.replace(/^Tracked$/, 'Reviewed')
			.replace(/^Not tracked$/, 'Not reviewed');

	function keys(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			if (q) {
				q = '';
				store.setFilterPart('q', '');
			} else if (panelOpen) panelOpen = false;
		}
	}
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && panelOpen && !e.defaultPrevented) panelOpen = false; }} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="bar" onkeydown={keys} role="search">
	<label class="search">
		<span class="sr-only">Search</span>
		<svg class="glyph" viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="6.5" /><path d="m16 16 4.5 4.5" /></svg>
		<input
			bind:this={searchEl}
			bind:value={q}
			oninput={onSearch}
			onkeydown={(e) => {
				if (e.key === 'Enter') {
					clearTimeout(timer);
					store.setFilterPart('q', q);
					(document.querySelector('[data-row]') as HTMLElement | null)?.focus();
				}
			}}
			placeholder="Search merchant or note"
			type="search"
			enterkeyhint="search"
		/>
	</label>
	<button class="toggle" class:on={active > 0} aria-expanded={panelOpen} onclick={() => (panelOpen = !panelOpen)}>
		<svg class="fi" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M7 12h10M10 18h4" /></svg> Filter{#if active > 0}<span class="count">{active}</span>{/if}
		<span class="dim2"><Icon name={panelOpen ? 'up' : 'down'} size={14} /></span>
	</button>
</div>

{#if store.filterChips.length > 0}
	<div class="chips">
		{#each store.filterChips as c (c.id)}
<span class="chip-wrap" animate:flip={{ duration: 240, easing: quintOut }} in:popIn={{ duration: 260 }} out:popIn={{ duration: 140 }}><Chip active onclick={() => store.removeChip(c.id)} oncontextmenu={(e) => { e.preventDefault(); store.removeChip(c.id); }} title="Remove this filter">
				{chipText(c)} <Icon name="close" size={12} />
			</Chip></span>
		{/each}
		{#if showCount}<span class="cap dim1 count-line">{store.filtered.length} of {store.transactions.length} rows</span>{/if}
		<button class="link cap clear" onclick={() => store.clearFilters()}>Clear all</button>
	</div>
{/if}

{#if panelOpen}
	<button class="scrim" aria-label="Close filters" onclick={() => (panelOpen = false)}></button>
	<div class="panel" role="group" aria-label="Filters">
		<div class="group">
			<span class="label">Accounts</span>
			<div class="wrap">
				{#each store.accountOptions as a, i (a.key)}
					<Chip active={store.filter.accounts.includes(a.key)} onclick={() => store.toggleAccount(a.key)} title={i < 6 ? `${a.label} (Alt+${i + 1})` : a.label}>
						<BankMark bank={a.bank} size={11} />{a.last4}
					</Chip>
				{/each}
			</div>
		</div>
		<div class="group">
			<span class="label">Show</span>
			<div class="wrap">
				<Chip active={store.filter.dir === 'in'} onclick={() => store.setFilterPart('dir', store.filter.dir === 'in' ? 'any' : 'in')}>In</Chip>
				<Chip active={store.filter.dir === 'out'} onclick={() => store.setFilterPart('dir', store.filter.dir === 'out' ? 'any' : 'out')}>Out</Chip>
				<Chip active={store.filter.tracked !== 'any'} onclick={() => store.cycle('tracked', ['any', 'tracked', 'untracked'])}>{reviewedLabel}</Chip>
				<Chip active={store.filter.transfers !== 'any'} onclick={() => store.cycle('transfers', ['any', 'only', 'hide'])}>
					{store.filter.transfers === 'only' ? 'Transfers only' : store.filter.transfers === 'hide' ? 'No transfers' : 'Transfers'}
				</Chip>
				<Chip active={(store.filter.pending ?? 'any') !== 'any'} onclick={() => store.cycle('pending', ['any', 'only', 'hide'])}>
					{store.filter.pending === 'hide' ? 'Settled only' : 'Pending'}
				</Chip>
				{#if Object.keys(store.linkedIds).length > 0}
					<Chip active={store.filter.bill !== 'any'} onclick={() => store.cycle('bill', ['any', 'has', 'none'])}>
						{store.filter.bill === 'has' ? 'Has bill' : store.filter.bill === 'none' ? 'No bill' : 'Bill'}
					</Chip>
				{/if}
			</div>
		</div>
		<div class="group">
			<span class="label">Category</span>
			<CategoryFilter compact />
		</div>
		<div class="group">
			<span class="label">Amount</span>
			<div class="wrap">
				<input class="amount" placeholder="Min" inputmode="decimal" bind:value={minText} onchange={() => setAmount('min', minText)} onwheel={(e) => wheel('min', e)} aria-label="Minimum amount" />
				<input class="amount" placeholder="Max" inputmode="decimal" bind:value={maxText} onchange={() => setAmount('max', maxText)} onwheel={(e) => wheel('max', e)} aria-label="Maximum amount" />
				<span class="cap dim3">1.5k · 2l · 1cr</span>
			</div>
		</div>
		<div class="group">
			<span class="label">Date</span>
			<div class="wrap">
				<span class="stepper" onwheel={(e) => { e.preventDefault(); stepMonth(e.deltaY < 0 ? 1 : -1); }}>
					<button aria-label="Previous month" onclick={() => stepMonth(-1)}><Icon name="left" size={16} /></button>
					<span class="cap month">{monthLabel}</span>
					<button aria-label="Next month" onclick={() => stepMonth(1)}><Icon name="right" size={16} /></button>
				</span>
				<Chip active={store.filter.month === '30d'} onclick={() => store.setFilterPart('month', store.filter.month === '30d' ? '' : '30d')}>30d</Chip>
				<Chip active={store.filter.month === thisMonth} onclick={() => store.setFilterPart('month', store.filter.month === thisMonth ? '' : thisMonth)}>This month</Chip>
			</div>
		</div>
		<div class="foot cap dim1">
			<span>{store.filtered.length} of {store.transactions.length} rows shown</span>
			<button class="done" onclick={() => (panelOpen = false)}>Done</button>
		</div>
	</div>
{/if}

<style>
	.bar {
		display: flex;
		gap: calc(6 * var(--dp));
		align-items: center;
	}
	.search {
		flex: 1;
		position: relative;
		display: flex;
		align-items: center;
	}
	.glyph {
		position: absolute;
		left: calc(10 * var(--dp));
		width: calc(12 * var(--dp));
		height: calc(12 * var(--dp));
		fill: none;
		stroke: var(--dim-2);
		stroke-width: 2;
		stroke-linecap: round;
		pointer-events: none;
	}
	input[type='search'] {
		width: 100%;
		height: calc(28 * var(--dp));
		padding: 0 calc(10 * var(--dp)) 0 calc(28 * var(--dp));
		border-radius: calc(8 * var(--dp));
		background: var(--chip);
		border: 1px solid transparent;
		transition: background-color 100ms var(--ease), border-color 100ms var(--ease);
	}
	input::placeholder {
		color: var(--dim-4);
	}
	input[type='search']:focus {
		background: rgb(var(--fg-rgb) / 0.12);
		border-color: var(--accent);
	}
	input[type='search']::-webkit-search-cancel-button {
		display: none;
	}
	.toggle {
		height: calc(28 * var(--dp));
		padding: 0 calc(10 * var(--dp));
		border-radius: calc(8 * var(--dp));
		background: var(--chip);
		font-size: var(--fs-caption);
		display: inline-flex;
		align-items: center;
		gap: calc(5 * var(--dp));
		white-space: nowrap;
	}
	@media (pointer: coarse) {
		input[type='search'],
		.toggle {
			height: 44px;
		}
	}
	.fi {
		width: 16px;
		height: 16px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
	}
	.toggle:hover {
		background: var(--chip-hover);
	}
	.toggle.on {
		background: var(--chip-active);
		color: var(--accent-text);
		font-weight: 700;
	}
	.count {
		min-width: calc(14 * var(--dp));
		height: calc(14 * var(--dp));
		border-radius: 99px;
		background: var(--accent);
		color: var(--bg);
		display: inline-grid;
		place-items: center;
		font-size: calc(9 * var(--dp));
		font-weight: 700;
		padding: 0 3px;
	}
	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: calc(5 * var(--dp));
		align-items: center;
	}
	.count-line {
		margin-left: auto;
	}
	.chips .clear {
		margin-left: auto;
	}
	.count-line + .clear {
		margin-left: 0;
	}
	.link {
		color: var(--accent);
		font-weight: 700;
	}
	.panel {
		display: grid;
		gap: calc(10 * var(--dp));
		padding: calc(10 * var(--dp)) var(--row-px);
		border-radius: var(--radius);
		background: var(--fill-normal);
		animation: open var(--t-mid) var(--ease-settle);
	}
	.group {
		display: grid;
		gap: calc(5 * var(--dp));
	}
	.label {
		font-size: var(--fs-caption);
		font-weight: 700;
		color: var(--dim-2);
	}
	.wrap {
		display: flex;
		flex-wrap: wrap;
		gap: calc(5 * var(--dp));
		align-items: center;
	}
	.amount {
		width: calc(80 * var(--dp));
		height: calc(26 * var(--dp));
		padding: 0 calc(8 * var(--dp));
		border-radius: calc(8 * var(--dp));
		background: var(--chip);
		border: 1px solid transparent;
	}
	.amount:focus {
		border-color: var(--accent);
	}
	.stepper {
		display: inline-flex;
		align-items: center;
		height: calc(26 * var(--dp));
		border-radius: 99px;
		background: var(--chip);
	}
	.stepper button {
		display: inline-grid;
		place-items: center;
		width: calc(24 * var(--dp));
		height: 100%;
		border-radius: 99px;
	}
	.stepper button:hover {
		background: var(--chip-hover);
	}
	.month {
		min-width: calc(80 * var(--dp));
		text-align: center;
	}
	.foot {
		display: flex;
		justify-content: space-between;
		align-items: center;
	}
	.done {
		color: var(--accent);
		font-weight: 700;
		min-height: 32px;
		padding: 0 calc(8 * var(--dp));
		border-radius: var(--radius);
	}
	.done:hover {
		background: rgb(var(--accent-rgb) / 0.1);
	}
	.scrim {
		display: none;
	}
	@media (max-width: 639px) {
		.scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 44;
			background: var(--scrim);
			animation: fade 180ms var(--ease);
		}
		.done {
			min-height: 44px;
		}
	}
	@keyframes fade {
		from {
			opacity: 0;
		}
	}
	/* Follow through: a 1% overshoot, then it settles. */
	@keyframes open {
		0% {
			opacity: 0;
			transform: scale(0.97);
		}
		70% {
			opacity: 1;
			transform: scale(1.01);
		}
	}
	@media (max-width: 639px) {
		.panel {
			position: fixed;
			left: 0;
			right: 0;
			/* Ends above the tab bar (QA R1-7). The page content is its own
			   stacking context (view-transition-name), so a z-index cannot
			   lift the sheet over the tab bar. */
			bottom: calc(65px + env(safe-area-inset-bottom)); /* the tab bar's height */
			z-index: 45;
			max-height: calc(80vh - 65px);
			overflow: auto;
			border-radius: 12px 12px 0 0;
			background: var(--bg);
			border-top: 1px solid var(--border-normal);
			padding: 16px;
			box-shadow: 0 -12px 40px rgb(0 0 0 / 0.45);
			animation: sheet 220ms var(--ease);
		}
		@keyframes sheet {
			from {
				transform: translateY(40px);
				opacity: 0;
			}
		}
	}
</style>
