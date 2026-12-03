<script lang="ts">
	// The money plan: envelope budgeting, every rupee of a month gets a job. Money in (salary and other
	// income of the month) is given to envelopes with steppers until nothing is left to assign; each
	// envelope shows what it spent, what is left and where it should be by today. Storage: txdb/budget.py;
	// the maths: Model.js budgetView / budgetSuggest (the same in the widget).
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { store, M } from '#lib/store.svelte.ts';
	import Header from '#lib/sections/Header.svelte';
	import Stepper from '#lib/split/Stepper.svelte';
	import { press } from '#lib/motion.ts';

	let month = $state(store.today.slice(0, 7));
	const shift = (d: number) => {
		const [y, m] = month.split('-').map(Number);
		const i = y * 12 + (m - 1) + d;
		month = `${Math.floor(i / 12)}-${String((i % 12) + 1).padStart(2, '0')}`;
	};
	const monthName = $derived(new Date(month + '-01T00:00:00').toLocaleString('en-IN', { month: 'long', year: 'numeric' }));
	const budget = $derived(store.snap?.budget ?? { envelopes: [], months: {} });
	const view = $derived(M.budgetView(budget, store.transactions, month, store.today));
	const suggest = $derived<Record<string, number>>(M.budgetSuggest(budget, store.transactions, month) as Record<string, number>);
	const unassigned = $derived(view.envelopes.filter((e: any) => !e.assigned && suggest[e.name] > 0));
	const r = (n: number) => (n < 0 ? '-' : '') + '₹' + M.formatGrouped(Math.round(Math.abs(n)));
	const GROUPS: [string, string, string][] = [
		['fixed', 'Fixed', 'Rent, bills and subscriptions: paid first'],
		['living', 'Living', 'What a normal month needs'],
		['lifestyle', 'Lifestyle', 'Eating out, shopping, fun: "safe to spend" comes from these'],
		['goals', 'Goals', 'Pay yourself first: investments, the emergency fund, money for big costs']
	];

	// Optimistic: the snapshot changes at once, the write follows.
	function assign(amounts: Record<string, number>) {
		store.write(['budget-assign', month, JSON.stringify(amounts)], (s: any) => {
			const b = s.budget ?? { envelopes: [], months: {} };
			return { ...s, budget: { ...b, months: { ...b.months, [month]: { ...(b.months?.[month] ?? {}), ...amounts } } } };
		});
	}
	function useSuggestions() {
		assign(Object.fromEntries(unassigned.map((e: any) => [e.name, suggest[e.name]])));
	}
	// An overspent envelope is covered from the one with the most left (goals and fixed ones last).
	function coverFrom(e: any) {
		const order = (x: any) => (x.group === 'lifestyle' ? 0 : x.group === 'living' ? 1 : 2);
		return view.envelopes
			.filter((x: any) => x.name !== e.name && x.left > 0)
			.sort((a: any, b: any) => order(a) - order(b) || b.left - a.left)[0];
	}
	function cover(e: any) {
		const src = coverFrom(e);
		if (!src) return;
		const amt = Math.min(-e.left, src.left);
		store.write(['budget-move', month, src.name, e.name, String(Math.round(amt * 100) / 100)], (s: any) => {
			const b = s.budget;
			const m = { ...(b.months?.[month] ?? {}) };
			m[src.name] = (Number(m[src.name]) || 0) - amt;
			m[e.name] = (Number(m[e.name]) || 0) + amt;
			return { ...s, budget: { ...b, months: { ...b.months, [month]: m } } };
		});
	}
	const pct = (a: number, b: number) => (b > 0 ? Math.min(100, (a / b) * 100) : a > 0 ? 100 : 0);
</script>

<svelte:head><title>Plan · pennywise</title></svelte:head>

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="top">
		<h1>Plan</h1>
		<div class="mnav">
			<button class="nav" aria-label="Previous month" onclick={() => shift(-1)}>‹</button>
			<span>{monthName}</span>
			<button class="nav" aria-label="Next month" onclick={() => shift(1)}>›</button>
		</div>
	</header>

	{#if !budget.envelopes.length}
		<section class="card start">
			<h2>Give every rupee a job</h2>
			<p>Each month, the money that comes in is shared out into envelopes: rent and bills first, then living costs, then eating out and fun, and goals like an emergency fund and your SIPs. Spending comes out of its envelope, so you always know what is left.</p>
			<button class="btn primary" use:press onclick={() => store.write(['budget-seed'])}>Start my plan</button>
		</section>
	{:else}
		<!-- what is left to give a job, and the one number for today -->
		<section class="card hero">
			<div class="toassign" class:ok={Math.abs(view.toAssign) < 1} class:bad={view.toAssign <= -1}>
				<span class="lbl">{view.toAssign <= -1 ? 'More assigned than came in' : 'Not assigned yet'}</span>
				<span class="num big">{Math.abs(view.toAssign) < 1 ? 'All money assigned ✓' : r(Math.abs(view.toAssign))}</span>
				<span class="sub">Money in <span class="num">{r(view.income)}</span> · assigned <span class="num">{r(view.assigned)}</span></span>
			</div>
			{#if view.safeToday != null}
				<div class="safe">
					<span class="lbl">Safe to spend today</span>
					<span class="num big">{r(view.safeToday)}</span>
					<span class="sub">{view.daysLeft} day{view.daysLeft === 1 ? '' : 's'} left</span>
				</div>
			{/if}
			{#if unassigned.length}
				<button class="btn" use:press onclick={useSuggestions}>Use suggestions for {unassigned.length} envelope{unassigned.length === 1 ? '' : 's'}</button>
				<p class="hint">From what you spent in the last three months. For rent and bills, the highest month.</p>
			{/if}
		</section>

		{#each GROUPS as [gid, gname, ghint] (gid)}
			{@const envs = view.envelopes.filter((e: any) => e.group === gid)}
			{#if envs.length}
				<section class="card grp">
					<h2 class="ghead">
						<span>{gname}</span>
						<span class="num">{r(envs.reduce((a: number, e: any) => a + e.spent, 0))} of {r(envs.reduce((a: number, e: any) => a + e.assigned, 0))}</span>
					</h2>
					<p class="hint">{ghint}</p>
					<ul class="envs">
						{#each envs as e (e.name)}
							<li class:over={e.over}>
								<div class="erow">
									<span class="ename">
										<b>{e.name}</b>
										<span class="ecats">{e.categories.join(', ') || 'set aside'}</span>
									</span>
									<Stepper label="{e.name}: assigned" prefix="₹" step={100} value={e.assigned} onchange={(v) => assign({ [e.name]: v })} />
								</div>
								{#if e.assigned > 0 || e.spent > 0}
									<div class="bar" aria-hidden="true">
										<span class="fill" style="width: {pct(e.spent, e.assigned)}%"></span>
										{#if gid !== 'goals' && e.pace > 0 && e.pace < e.assigned}<i class="tick" style="left: {pct(e.pace, e.assigned)}%" title="Where it should be by today"></i>{/if}
									</div>
									<div class="estate">
										{#if e.over}
											<span class="bad"><span class="num">{r(-e.left)}</span> over</span>
											{#if coverFrom(e)}<button class="link" onclick={() => cover(e)}>Cover from {coverFrom(e).name}</button>{/if}
										{:else}
											<span><span class="num">{r(e.spent)}</span> spent · <b class="num">{r(e.left)}</b> left</span>
											{#if gid !== 'goals' && e.spent > e.pace + 1 && e.assigned > 0}<span class="warn">ahead of pace</span>{/if}
										{/if}
									</div>
								{/if}
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		{/each}

		{#if view.unplanned > 0}
			<p class="hint card unpl">₹{M.formatGrouped(Math.round(view.unplanned))} this month is in categories no envelope holds. Add them to an envelope so the plan sees them.</p>
		{/if}
	{/if}
</main>

<style>
	.page { width: min(100%, 640px); margin: 0 auto; padding: 8px 16px 64px; display: grid; gap: 16px; }
	.page.wide { padding: 24px 28px 64px; }
	.top { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
	h1 { margin: 0; font-size: var(--t-xl); }
	.mnav { display: flex; align-items: center; gap: 4px; font-weight: 600; font-size: 14px; }
	.nav { width: 40px; height: 40px; border-radius: 12px; background: var(--chip); font-size: 18px; }
	.card { display: grid; gap: 12px; }
	.start p { margin: 0; color: var(--dim-1); line-height: 1.5; font-size: 14px; }
	.start h2, .ghead { margin: 0; }
	.hero { grid-template-columns: 1fr auto; align-items: start; }
	.hero > .btn, .hero > .hint { grid-column: 1 / -1; }
	.toassign, .safe { display: grid; gap: 2px; }
	.safe { text-align: right; }
	.lbl { font-size: 12px; font-weight: 600; color: var(--dim-2); }
	.big { font-size: 22px; font-weight: 600; }
	.toassign .big { color: var(--pending); }
	.toassign.ok .big { color: var(--credit); font-size: 18px; }
	.toassign.bad .big { color: var(--debit); }
	.safe .big { color: var(--credit); }
	.sub { font-size: 12px; color: var(--dim-2); }
	.num { font-variant-numeric: tabular-nums; }
	.hint { margin: 0; font-size: 12px; color: var(--dim-2); }
	.btn { min-height: 44px; padding: 0 16px; border-radius: 16px; font-weight: 600; background: var(--chip); }
	.btn.primary { background: var(--accent-container); color: var(--accent-text); justify-self: start; }
	.ghead { display: flex; justify-content: space-between; align-items: baseline; font-size: 15px; }
	.ghead .num { font-size: 12px; font-weight: 600; color: var(--dim-2); }
	.envs { list-style: none; margin: 0; padding: 0; display: grid; }
	.envs li { display: grid; gap: 8px; padding: 12px 0; border-top: 1px solid var(--sep); }
	.erow { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
	.ename { display: grid; min-width: 0; flex: 1 1 140px; }
	.ename b { font-size: 14px; }
	.ecats { font-size: 11px; color: var(--dim-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.bar { position: relative; height: 6px; border-radius: 4px; background: var(--track); }
	.fill { position: absolute; inset: 0 auto 0 0; border-radius: 4px; background: var(--credit); }
	li.over .fill { background: var(--debit); }
	.tick { position: absolute; top: -3px; width: 2px; height: 12px; border-radius: 1px; background: var(--fg); opacity: 0.6; }
	.estate { display: flex; justify-content: space-between; gap: 12px; font-size: 12px; color: var(--dim-2); }
	.bad { color: var(--debit); font-weight: 600; }
	.warn { color: var(--pending); }
	.link { color: var(--accent-text); font-weight: 600; min-height: 32px; }
	.unpl { padding: 12px 16px; }
</style>
