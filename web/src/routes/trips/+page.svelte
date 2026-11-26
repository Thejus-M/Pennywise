<script lang="ts">
	// Trips: what each journey cost. A trip takes every payment in its dates (any account), plus rows
	// added by hand, minus rows removed by hand (txdb trips). Its spends are left out of everyday
	// spending and shown as one figure. The open trip lives in the URL (?id=).
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { press } from '#lib/motion.ts';
	import Header from '#lib/sections/Header.svelte';

	/* eslint-disable @typescript-eslint/no-explicit-any */
	const trips = $derived<any[]>(store.snap?.trips ?? []);
	const selId = $derived(Number(page.url.searchParams.get('id')) || null);
	const sel = $derived(selId ? trips.find((t) => t.id === selId) ?? null : null);
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(Number(n) || 0)));
	const colorOf = (name: string) => store.categories.find((c: any) => c.name === name)?.color || 'var(--dim-4)';
	const nameOf = (t: any) => M.transactionDisplayName(t, store.merchantNames);
	const dayLabel = (iso: string) => M.formatShortDate(iso, true);
	const span = (t: any) => (t.start === t.end ? dayLabel(t.start) : dayLabel(t.start) + ' – ' + dayLabel(t.end));
	/** What a row cost me: my share of a split, the unrefunded part. */
	const cost = (t: any) => Math.max(0, (t.split ? t.split.myShare : -t.amount) - (t.refundedAmount || 0));

	// ---- new trip
	let name = $state('');
	let start = $state('');
	let end = $state('');
	const overlap = $derived(start && end ? trips.find((t) => t.start <= end && t.end >= start && t.id !== editing) : null);
	const canSave = $derived(name.trim() !== '' && !!start && !!end && start <= end && !overlap);
	let editing = $state<number | null>(null);
	function startEdit(t: any) {
		editing = t.id;
		name = t.name;
		start = t.start;
		end = t.end;
	}
	function save() {
		if (!canSave) return;
		if (editing) store.write(['trip-edit', String(editing), name.trim(), start, end]);
		else store.write(['trip-create', name.trim(), start, end]);
		editing = null;
		name = start = end = '';
	}

	// ---- the open trip
	const rows = $derived(sel ? store.transactions.filter((t: any) => t.tripId === sel.id).sort((a: any, b: any) => a.date.localeCompare(b.date)) : []);
	const shift = (iso: string, d: number) => {
		const x = new Date(iso + 'T00:00:00');
		x.setDate(x.getDate() + d);
		return x.toISOString().slice(0, 10);
	};
	// payments in the week around the trip that are in no trip: to add by hand
	const near = $derived(
		sel
			? store.transactions
					.filter((t: any) => t.amount < 0 && !t.transferId && !t.transferSelf && t.refundOf === undefined
						&& (t.tripId === undefined || t.tripId === null) && t.date >= shift(sel.start, -7) && t.date <= shift(sel.end, 7))
					.sort((a: any, b: any) => a.date.localeCompare(b.date))
			: []
	);
	let adding = $state(false);
	let armDelete = $state(false);
	function remove(t: any) {
		store.write(['trip-remove', String(sel.id), t.id]);
	}
	function add(t: any) {
		store.write(['trip-add', String(sel.id), t.id]);
	}
	function del() {
		if (!armDelete) {
			armDelete = true;
			setTimeout(() => (armDelete = false), 3000);
			return;
		}
		store.write(['trip-delete', String(sel.id)]);
		goto('/trips');
	}
</script>

<svelte:head><title>Trips · pennywise</title></svelte:head>

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="top">
		<div>
			<h1>Trips</h1>
			<p class="lead">Every payment in a trip's dates is in it; remove the ones that were not. Trips are left out of everyday spending and shown as one figure.</p>
		</div>
	</header>

	<div class="cols" class:open={!!sel}>
		<section class="card list" aria-label="Trips">
			<form class="new" onsubmit={(e) => { e.preventDefault(); save(); }}>
				<input placeholder="Trip name (Goa)" bind:value={name} aria-label="Trip name" />
				<label>From <input type="date" bind:value={start} /></label>
				<label>To <input type="date" bind:value={end} min={start} /></label>
				<button class="btn primary" type="submit" disabled={!canSave} use:press>{editing ? 'Save trip' : 'New trip'}</button>
				{#if editing}<button class="btn" type="button" use:press onclick={() => { editing = null; name = start = end = ''; }}>Cancel</button>{/if}
				{#if overlap}<p class="warn">These dates overlap “{overlap.name}”.</p>{/if}
			</form>
			{#if trips.length === 0}
				<p class="empty">No trips yet. Name one and pick its dates.</p>
			{:else}
				<ul>
					{#each trips as t (t.id)}
						<li>
							<button class="trip" class:current={sel?.id === t.id} use:press onclick={() => goto(`/trips?id=${t.id}`, { replaceState: store.wide })}>
								<span class="nm">✈ {t.name}</span>
								<span class="num">{r(t.total)}</span>
								<span class="sub">{span(t)} · {t.days} {t.days === 1 ? 'day' : 'days'} · {t.count} {t.count === 1 ? 'payment' : 'payments'}</span>
								<span class="bar" aria-hidden="true">{#each t.byCategory as c (c.category)}<span style="flex: {c.amount}; background: {colorOf(c.category)}"></span>{/each}</span>
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</section>

		{#if sel}
			<section class="card view" aria-label="Trip {sel.name}">
				<div class="head">
					<div>
						<h2>✈ {sel.name}</h2>
						<p class="sub">{span(sel)} · {sel.days} {sel.days === 1 ? 'day' : 'days'}</p>
					</div>
					<span class="total num">{r(sel.total)}</span>
				</div>
				{#if sel.byCategory.length}
					<div class="bar big" aria-hidden="true">{#each sel.byCategory as c (c.category)}<span style="flex: {c.amount}; background: {colorOf(c.category)}"></span>{/each}</div>
					<ul class="cats">
						{#each sel.byCategory as c (c.category)}
							<li><span class="dot" style="background: {colorOf(c.category)}"></span><span>{c.category}</span><span class="num">{r(c.amount)}</span></li>
						{/each}
					</ul>
				{/if}
				<h3>Payments <span class="sub">{rows.length}</span></h3>
				<ul class="rows">
					{#each rows as t (t.id)}
						<li>
							<span class="d">{M.formatShortDate(t.date)}</span>
							<span class="nm">{nameOf(t)}{#if t.split}<span class="sub"> · my share</span>{/if}</span>
							<span class="num">{r(cost(t))}</span>
							<button class="x" title="Not for this trip" aria-label="Remove {nameOf(t)} from the trip" use:press onclick={() => remove(t)}>✕</button>
						</li>
					{/each}
				</ul>
				<div class="acts">
					<button class="btn" use:press onclick={() => (adding = !adding)}>{adding ? 'Done adding' : 'Add payments'}</button>
					<button class="btn" use:press onclick={() => startEdit(sel)}>Edit</button>
					<button class="btn danger" use:press onclick={del}>{armDelete ? 'Click again to delete' : 'Delete trip'}</button>
				</div>
				{#if adding}
					<p class="sub">Payments in the week around the trip that are in no trip:</p>
					{#if near.length === 0}<p class="empty">None.</p>{/if}
					<ul class="rows">
						{#each near as t (t.id)}
							<li>
								<span class="d">{M.formatShortDate(t.date)}</span>
								<span class="nm">{nameOf(t)}</span>
								<span class="num">{r(cost(t))}</span>
								<button class="x add" title="Add to the trip" aria-label="Add {nameOf(t)} to the trip" use:press onclick={() => add(t)}>＋</button>
							</li>
						{/each}
					</ul>
				{/if}
			</section>
		{/if}
	</div>
</main>

<style>
	.top h1 { margin: 0; }
	.lead { margin: 4px 0 0; color: var(--dim-2); font-size: 13px; }
	.cols { display: grid; gap: 16px; margin-top: 16px; }
	.wide .cols.open { grid-template-columns: minmax(280px, 380px) 1fr; align-items: start; }
	.card { padding: 14px; }
	.new { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-bottom: 12px; }
	.new input { padding: 6px 8px; border-radius: 8px; border: 1px solid var(--sep); background: var(--sunken); color: var(--fg); font: inherit; }
	.new label { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--dim-2); }
	.warn { width: 100%; margin: 0; color: var(--debit); font-size: 12px; }
	.empty { color: var(--dim-2); font-size: 13px; }
	ul { list-style: none; margin: 0; padding: 0; }
	.trip { width: 100%; display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; padding: 10px; border: 0; border-radius: 10px; background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer; }
	.trip:hover, .trip.current { background: var(--fill-hover); }
	.trip .nm { font-weight: 600; }
	.sub { color: var(--dim-2); font-size: 12px; }
	.trip .sub { grid-column: 1 / -1; }
	.bar { grid-column: 1 / -1; display: flex; height: 4px; border-radius: 2px; overflow: hidden; gap: 1px; margin-top: 4px; }
	.bar.big { height: 8px; border-radius: 4px; margin: 10px 0; }
	.head { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; }
	.head h2 { margin: 0; }
	.total { font-size: 22px; font-weight: 700; }
	.cats li { display: grid; grid-template-columns: 10px 1fr auto; gap: 8px; align-items: center; font-size: 13px; padding: 2px 0; }
	.dot { width: 8px; height: 8px; border-radius: 50%; }
	h3 { margin: 16px 0 6px; font-size: 14px; }
	.rows li { display: grid; grid-template-columns: 64px 1fr auto 28px; gap: 8px; align-items: center; padding: 5px 0; border-bottom: 1px solid var(--sep); font-size: 13px; }
	.rows .d { color: var(--dim-2); }
	.x { border: 0; background: transparent; color: var(--dim-2); cursor: pointer; font: inherit; border-radius: 6px; }
	.x:hover { background: var(--fill-hover); color: var(--debit); }
	.x.add:hover { color: var(--credit); }
	.acts { display: flex; flex-wrap: wrap; gap: 8px; margin: 12px 0; }
	.btn { height: calc(28 * var(--dp)); padding: 0 calc(12 * var(--dp)); border-radius: var(--radius); font: inherit; font-size: var(--fs-caption); font-weight: 700; color: var(--fg); background: var(--fill-normal); border: 1px solid var(--border-normal); cursor: pointer; white-space: nowrap; }
	.btn:hover:not(:disabled) { background: var(--fill-hover); }
	.btn:disabled { opacity: 0.45; cursor: default; }
	.btn.primary { color: var(--accent); background: rgb(var(--accent-rgb) / 0.08); border-color: rgb(var(--accent-rgb) / 0.45); }
	.btn.danger { color: var(--debit); }
</style>
