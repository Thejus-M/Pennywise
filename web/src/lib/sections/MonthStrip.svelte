<script lang="ts">
	// The month strip at the top of Transactions, like Cashew's: old to new, left to right, this month last, scrolling
	// sideways; the selected one is marked and kept in view. There is no "All": the page opens on this month
	// (when no period is asked for), and a click shows that month (store.filter.month, kept in the URL as ?month=).
	// Below: the money of the rows shown. The filter is shared with Home, so the month set here on its own is
	// taken back when the page closes.
	import { onDestroy, tick } from 'svelte';
	import { store, M } from '#lib/store.svelte.ts';
	import { monthStrip } from '#lib/monthStrip.ts';

	let { ready = true }: { ready?: boolean } = $props();
	const sel = $derived(store.filter.month ?? '');
	const thisMonth = $derived(store.today.slice(0, 7));
	const months = $derived(
		monthStrip(
			store.transactions.map((t: any) => t.date),
			store.today,
			sel
		)
	);
	// no month and no period asked for: this month (after the URL is read, so a link's period wins)
	let auto = '';
	$effect(() => {
		if (!ready || !thisMonth) return;
		const f = store.filter;
		if (!f.month && !f.from && !f.to) {
			auto = thisMonth;
			store.setFilterPart('month', thisMonth);
		}
	});
	onDestroy(() => {
		if (auto && store.filter.month === auto) store.setFilterPart('month', '');
	});
	const sum = $derived(M.spendSummary(store.filtered, () => true));
	const rs = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n) * 100) / 100);

	let strip = $state<HTMLDivElement>();
	let first = true;
	function pick(ym: string) {
		if (ym !== sel) store.setFilterPart('month', ym);
		auto = '';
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
		{#each months as m (m.ym)}
			<button role="tab" aria-selected={m.ym === sel} tabindex={m.ym === sel ? 0 : -1} onclick={() => pick(m.ym)}>{m.label}</button>
		{/each}
	</div>
	<dl class="sum">
		<div><dt>Spent</dt><dd class="num debit">{rs(sum.spent)}</dd></div>
		<div><dt>Income</dt><dd class="num credit">{rs(sum.income)}</dd></div>
		<div><dt>Net</dt><dd class="num" class:debit={sum.net < 0} class:credit={sum.net > 0}>{sum.net < 0 ? '−' : ''}{rs(sum.net)}</dd></div>
	</dl>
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
		padding: 0 2px;
		scroll-padding: 0 2px;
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
	/* three equal columns, label over amount, lined up with the first month (same left padding) */
	.sum {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
		margin: 0;
		padding: 8px 16px 10px;
	}
	.sum div {
		min-width: 0;
	}
	.sum dt {
		color: var(--dim-2);
		font-size: 11px;
	}
	.sum dd {
		margin: 2px 0 0;
		font-size: 13px;
		font-weight: 600;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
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
