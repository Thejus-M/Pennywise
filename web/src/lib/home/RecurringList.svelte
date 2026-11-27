<script lang="ts">
	// Every recurring series from Cashew (dev mode): paid this cycle, not paid yet, or ended.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';

	let showEnded = $state(false);
	const all = $derived<any[]>(store.snap?.recurring ?? []);
	const list = $derived<any[]>(M.recurringOrder(all, showEnded));
	const ended = $derived(all.filter((s: any) => !s.active || s.state === 'ended').length);
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(Number(n) || 0)));
	const pill = (s: any) => (s.state === 'paid' ? ['Paid', 'credit'] : s.state === 'late' ? ['Not paid', 'debit'] : s.state === 'ended' || !s.active ? ['Ended', 'muted'] : ['Not paid', (Number(s.inDays) || 0) <= 3 ? 'pending' : 'muted']);
</script>

{#if all.length}
	<section class="card rec" id="recurring" aria-label="Recurring payments">
		<h2 class="card-title">
			<span>Recurring{#if store.recurringLate} <span class="pw-tag debit">{store.recurringLate} overdue</span>{/if}</span>
			{#if ended}<button class="btn ghost" onclick={() => (showEnded = !showEnded)}>{showEnded ? 'Hide ended' : `Show ended (${ended})`}</button>{/if}
		</h2>
		<ul>
			{#each list as s (s.title + s.account + s.next)}
				{@const [p, tone] = pill(s)}
				<li>
					<span class="nm">{s.title}<span class="sub">{M.recurringLine(s)}</span></span>
					<span class="amt num">{r(s.amount)}</span>
					<span class="pw-tag st {tone}">{p}{#if s.state !== 'paid' && s.active && s.state !== 'ended'}<span class="when">, {M.recurringStateText(s).text}</span>{/if}</span>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<style>
	ul { list-style: none; margin: 0; padding: 0; }
	li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: var(--s-1) var(--s-3); align-items: center; padding: var(--s-2) 0; border-top: 1px solid var(--sep); }
	.nm { display: grid; min-width: 0; font-size: var(--t-sm); font-weight: 600; }
	.nm, .sub { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sub { color: var(--dim-2); font-size: var(--t-xs); font-weight: 400; }
	.amt { font-weight: 700; font-size: var(--t-sm); text-align: right; }
	.st { grid-column: 1 / -1; justify-self: start; }
	.st.pending { color: var(--pending); background: color-mix(in srgb, var(--pending) 14%, transparent); }
	.when { font-weight: 400; }
</style>
