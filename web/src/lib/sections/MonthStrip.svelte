<script lang="ts">
	// The month strip at the top of Transactions, like Cashew's: All, then every month old to new, scrolling
	// sideways; the selected one is marked and kept in the middle. A click shows that month (store.filter.month,
	// kept in the URL as ?month=); the selected month again, or All, shows every month. Below: the money of the
	// rows shown.
	import { tick } from 'svelte';
	import { store, M } from '#lib/store.svelte.ts';
	import { monthStrip } from '#lib/monthStrip.ts';

	const sel = $derived(store.filter.month ?? '');
	const all = $derived(!sel && !store.filter.from && !store.filter.to);
	const months = $derived(
		monthStrip(
			store.transactions.map((t: any) => t.date),
			store.today,
			sel
		)
	);
	const sum = $derived(M.spendSummary(store.filtered, () => true));
	const rs = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n) * 100) / 100);

	let strip = $state<HTMLDivElement>();
	let first = true;
	function pick(ym: string) {
		store.setFilterPart('month', !ym || ym === sel ? '' : ym);
	}
	// keep the selected month in the middle (on load, and after every change)
	$effect(() => {
		void sel;
		void months.length;
		tick().then(() => {
			const el = strip?.querySelector<HTMLElement>('[aria-selected="true"]');
			if (!el || !strip) return;
			// positions from the boxes, not offsetLeft (that counts from the nearest positioned parent)
			const a = el.getBoundingClientRect();
			const b = strip.getBoundingClientRect();
			const left = strip.scrollLeft + (a.left - b.left) - (b.width - a.width) / 2;
			strip.scrollTo({ left: Math.max(0, left), behavior: first ? 'auto' : 'smooth' });
			first = false;
		});
	});
	function onKey(e: KeyboardEvent) {
		if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
		e.preventDefault();
		const tabs = [...(strip?.querySelectorAll<HTMLButtonElement>('[role="tab"]') ?? [])];
		const i = tabs.indexOf(document.activeElement as HTMLButtonElement);
		const to = tabs[Math.max(0, Math.min(tabs.length - 1, (i < 0 ? tabs.length - 1 : i) + (e.key === 'ArrowLeft' ? -1 : 1)))];
		to?.focus();
		to?.click();
	}
</script>

<div class="ms">
	<div class="strip" role="tablist" aria-label="Month" tabindex="-1" bind:this={strip} onkeydown={onKey}>
		<button role="tab" aria-selected={all} tabindex={all ? 0 : -1} onclick={() => pick('')}>All</button>
		{#each months as m (m.ym)}
			<button role="tab" aria-selected={m.ym === sel} tabindex={m.ym === sel ? 0 : -1} onclick={() => pick(m.ym)}>{m.label}</button>
		{/each}
	</div>
	<p class="sum">
		<span>Spent <b class="num debit">{rs(sum.spent)}</b></span>
		<span>Income <b class="num credit">{rs(sum.income)}</b></span>
		<span>Net <b class="num" class:debit={sum.net < 0} class:credit={sum.net > 0}>{sum.net < 0 ? '−' : ''}{rs(sum.net)}</b></span>
	</p>
</div>

<style>
	.ms {
		/* never wider than its column: the strip scrolls inside it (a phone page grew wide without this) */
		min-width: 0;
		max-width: 100%;
		overflow: hidden;
		border-bottom: 1px solid var(--sep);
	}
	.strip {
		display: flex;
		width: 100%;
		gap: 4px;
		overflow-x: auto;
		scrollbar-width: none;
		padding: 0 8px;
		scroll-padding: 0 8px;
	}
	.strip::-webkit-scrollbar {
		display: none;
	}
	[role='tab'] {
		flex: none;
		position: relative;
		min-height: 44px;
		padding: 0 14px;
		border: 0;
		background: none;
		color: var(--dim-2);
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		border-radius: 8px 8px 0 0;
	}
	[role='tab']:hover {
		color: var(--fg);
	}
	[role='tab'][aria-selected='true'] {
		color: var(--accent-text, var(--accent));
		font-weight: 700;
	}
	[role='tab'][aria-selected='true']::after {
		content: '';
		position: absolute;
		left: 12px;
		right: 12px;
		bottom: 0;
		height: 3px;
		border-radius: 3px 3px 0 0;
		background: currentColor;
	}
	[role='tab']:focus-visible {
		outline: 2px solid var(--accent-text, var(--accent));
		outline-offset: -2px;
	}
	.sum {
		display: flex;
		flex-wrap: wrap;
		gap: 4px 16px;
		margin: 0;
		padding: 8px 16px;
		color: var(--dim-2);
		font-size: 12px;
	}
	.sum b {
		font-weight: 600;
	}
	.num {
		font-family: var(--mono);
	}
	.debit {
		color: var(--debit);
	}
	.credit {
		color: var(--credit);
	}
</style>
