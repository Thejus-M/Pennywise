<script lang="ts">
	// Trips: plan a journey with a budget; every payment in its dates joins it by itself. The page lists the
	// trip on now (with money left per day), the ones coming up, and the past ones. A trip opens on its own
	// page (/trips/<id>). Trip spending is kept out of everyday spending and shown as one figure.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { press } from '#lib/motion.ts';
	import Header from '#lib/sections/Header.svelte';
	import PlanSheet from '#lib/trips/PlanSheet.svelte';
	import { budgetBar, rangeLabel, whenLabel } from '#lib/trips/trips.ts';

	const year = new Date().getFullYear();
	const all = $derived<any[]>(store.trips);
	const now = $derived(all.filter((t) => t.status === 'now'));
	const coming = $derived(all.filter((t) => t.status === 'planned').sort((a, b) => a.start.localeCompare(b.start)));
	const past = $derived(all.filter((t) => t.status === 'done'));
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(Number(n) || 0)));
	let planning = $state(false);
	const open = (id: number) => goto(`/trips/${id}`);
</script>

<svelte:head><title>Trips · pennywise</title></svelte:head>

<main class="pw-page trips" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="pw-head">
		<div class="ttl">
			<span class="eyebrow">{now.length ? 'On a trip now' : coming.length ? `${coming.length} coming up` : 'Travel'}</span>
			<h1 class="pw-title">Trips</h1>
			<p class="lead">Payments in a trip's dates join it by themselves. Trips stay out of everyday spending.</p>
		</div>
		{#if all.length}<button class="btn primary" use:press onclick={() => (planning = true)}>Plan a trip</button>{/if}
	</header>

	{#if all.length === 0}
		<section class="card hero empty">
			<span class="eyebrow">No trips yet</span>
			<h2>Keep a trip's spending together</h2>
			<ol>
				<li><b>Name it and pick the dates.</b> Add a budget if you like.</li>
				<li><b>Payments in those dates join by themselves,</b> from every account.</li>
				<li><b>Take out what was not for the trip,</b> and add tickets or hotels paid before.</li>
			</ol>
			<button class="btn primary" use:press onclick={() => (planning = true)}>Plan a trip</button>
		</section>
	{/if}

	{#each now as t, i (t.id)}
		{@const b = budgetBar(t.total, t.budget)}
		<button class="card now lift-on-hover" class:hero={i === 0} use:press onclick={() => open(t.id)}>
			<span class="nowtop">
				<span class="pw-tag accent">On now</span>
				<span class="sub">{whenLabel(t)}. {rangeLabel(t.start, t.end, year)}</span>
			</span>
			<span class="hname">{t.name}{#if t.place}<span class="place">, {t.place}</span>{/if}</span>
			<span class="spent"><span class="display">{r(t.total)}</span>{#if t.budget}<span class="of">of {r(t.budget)}</span>{/if}</span>
			{#if t.budget}
				<span class="bar {b.tone}"><span style="width:{b.pct * 100}%"></span></span>
				<span class="left {b.tone}">
					{#if t.overBudget}<b>{r(-t.left)} over budget</b>
					{:else}<b>{r(t.left)} left</b>, about <b class="num">{r(t.perDayLeft)}</b> a day for {t.daysLeft} {t.daysLeft === 1 ? 'day' : 'days'}{/if}
				</span>
			{:else}
				<span class="left"><span class="num">{r(t.perDaySpent)}</span> a day so far. No budget set.</span>
			{/if}
		</button>
	{/each}

	{#if coming.length}
		<section class="grp">
			<h2 class="eyebrow">Coming up</h2>
			<ul class="list card">
				{#each coming as t (t.id)}
					<li>
						<button class="row" use:press onclick={() => open(t.id)}>
							<span class="ic" aria-hidden="true">✈</span>
							<span class="nm">{t.name}<span class="sub">{#if t.place}{t.place}, {/if}{rangeLabel(t.start, t.end, year)}. {whenLabel(t)}</span></span>
							<span class="fig">{#if t.budget}<span class="num">{r(t.budget)}</span><span class="sub">budget</span>{:else}<span class="sub">No budget</span>{/if}</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}

	{#if past.length}
		<section class="grp">
			<h2 class="eyebrow">Past trips</h2>
			<ul class="list card">
				{#each past as t (t.id)}
					<li>
						<button class="row" use:press onclick={() => open(t.id)}>
							<span class="ic done" aria-hidden="true">✈</span>
							<span class="nm">{t.name}<span class="sub">{#if t.place}{t.place}, {/if}{rangeLabel(t.start, t.end, year)}. {t.count} {t.count === 1 ? 'payment' : 'payments'}</span></span>
							<span class="fig"><span class="num">{r(t.total)}</span>{#if t.budget}<span class="sub" class:over={t.overBudget} class:under={!t.overBudget}>{t.overBudget ? r(-t.left) + ' over' : r(t.left) + ' under'}</span>{/if}</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
</main>

{#if planning}<PlanSheet onclose={() => (planning = false)} onsaved={open} />{/if}

<style>
	.trips { max-width: 960px; }
	.trips:not(.wide) { padding: 0 var(--s-3) var(--s-10); gap: var(--s-5); }
	.ttl { display: grid; gap: var(--s-1); min-width: 0; }
	.lead { margin: var(--s-1) 0 0; color: var(--dim-2); font-size: var(--t-sm); max-width: 52ch; }
	.empty { display: grid; justify-items: start; gap: var(--s-3); }
	.empty h2 { margin: 0; font-size: var(--t-xl); font-weight: 800; letter-spacing: -0.02em; }
	.empty ol { margin: 0; padding-left: var(--s-5); display: grid; gap: var(--s-2); color: var(--dim-1); font-size: var(--t-md); }
	.empty b { color: var(--fg); font-weight: 650; }
	.now { display: grid; gap: var(--s-2); width: 100%; border: 0; text-align: left; color: var(--fg); font: inherit; cursor: pointer; }
	.now:focus-visible, .row:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	.nowtop { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s-2) var(--s-3); }
	.hname { font-size: var(--t-lg); font-weight: 750; }
	.place { color: var(--dim-2); font-weight: 500; }
	.sub { display: block; color: var(--dim-2); font-size: var(--t-xs); font-weight: 500; font-family: var(--sans); }
	.nowtop .sub { display: inline; }
	.spent { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--s-1) var(--s-3); margin-top: var(--s-1); }
	.of { color: var(--dim-2); font-size: var(--t-md); font-weight: 600; }
	.bar { height: 8px; border-radius: var(--radius-pill); background: var(--track); overflow: hidden; }
	.bar span { display: block; height: 100%; border-radius: inherit; background: var(--credit); transition: width 400ms var(--ease-out); }
	.bar.near span { background: var(--pending); }
	.bar.over span { background: var(--debit); }
	.left { font-size: var(--t-sm); color: var(--dim-1); }
	.left b { color: var(--fg); }
	.left.over b { color: var(--debit); }
	.grp { display: grid; gap: var(--s-2); }
	.grp h2 { margin: 0; }
	.list { list-style: none; margin: 0; padding: var(--s-1); display: grid; }
	.list li + li { border-top: 1px solid var(--sep); }
	.row { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: var(--s-3); width: 100%; min-height: 60px; padding: var(--s-2) var(--s-3); border: 0; border-radius: var(--radius); background: none; color: var(--fg); font: inherit; text-align: left; cursor: pointer; transition: background var(--t-fast); }
	.row:hover { background: var(--fill-hover); }
	.ic { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; background: var(--accent-container); color: var(--accent-text); }
	.ic.done { background: var(--chip); color: var(--dim-2); }
	.nm { display: grid; min-width: 0; font-weight: 650; font-size: var(--t-md); }
	.fig { display: grid; justify-items: end; font-weight: 700; font-size: var(--t-sm); white-space: nowrap; }
	.over { color: var(--debit); }
	.under { color: var(--credit); }
	@media (prefers-reduced-motion: reduce) { .bar span { transition: none; } }
	@media (max-width: 899px) {
		.pw-head { flex-direction: column; align-items: stretch; }
		.pw-head .btn { width: 100%; }
		.nm, .nm .sub { white-space: nowrap; text-overflow: ellipsis; overflow: hidden; }
	}
</style>
