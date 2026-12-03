<script lang="ts">
	// Home: the money plan in one line: safe to spend today, what is still to give a job, and the
	// envelope most ahead of its pace. Opens the Plan page. Nothing until a plan exists.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';
	const budget = $derived(store.snap?.budget ?? { envelopes: [], months: {} });
	const v = $derived(M.budgetView(budget, store.transactions, store.today.slice(0, 7), store.today));
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n)));
	const watch = $derived(
		v.envelopes
			.filter((e: any) => e.group === 'lifestyle' && e.assigned > 0)
			.sort((a: any, b: any) => (b.spent - b.pace) / b.assigned - (a.spent - a.pace) / a.assigned)[0]
	);
</script>

<a class="card plan" href="/plan">
	{#if !budget.envelopes.length}
		<span class="t"><b>Make a money plan</b><span class="s">Give every rupee a job: see what is safe to spend each day.</span></span>
		<span class="go">Start ›</span>
	{:else}
		<span class="t">
			<span class="l">Safe to spend today</span>
			<b class="num big">{v.safeToday != null ? r(v.safeToday) : '–'}</b>
			<span class="s">
				{#if Math.abs(v.toAssign) >= 1}<span class="pend">{r(v.toAssign)} {v.toAssign > 0 ? 'to give a job' : 'over-assigned'}</span>{:else}every rupee has a job{/if}
				{#if watch} · {watch.name} <span class="num">{r(watch.left)}</span> left{/if}
			</span>
		</span>
		<span class="go">Plan ›</span>
	{/if}
</a>

<style>
	.plan { display: flex; align-items: center; justify-content: space-between; gap: 12px; color: inherit; text-decoration: none; }
	.t { display: grid; gap: 2px; min-width: 0; }
	.l { font-size: 12px; font-weight: 600; color: var(--dim-2); }
	.big { font-size: 22px; color: var(--credit); }
	.num { font-variant-numeric: tabular-nums; }
	.s { font-size: 12px; color: var(--dim-2); }
	.pend { color: var(--pending); font-weight: 600; }
	.go { flex: none; color: var(--accent-text); font-weight: 600; font-size: 13px; }
</style>
