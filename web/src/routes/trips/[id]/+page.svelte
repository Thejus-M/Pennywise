<script lang="ts">
	// One trip, phone first. Three tabs: Overview (money and categories), Payments (the trip's payments as
	// normal rows; Select to take some out; + Add for tickets and bookings paid earlier), Rules (what never
	// counts in a trip). On wide screens all three show side by side. The tab lives in the URL (?tab=).
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { press, rise, glide } from '#lib/motion.ts';
	import Header from '#lib/sections/Header.svelte';
	import Sheet from '#lib/split/Sheet.svelte';
	import PlanSheet from '#lib/trips/PlanSheet.svelte';
	import PickRow from '#lib/trips/PickRow.svelte';
	import TxnRow from '#lib/sections/TxnRow.svelte';
	import RowPanel from '#lib/sections/RowPanel.svelte';
	import { addDays, budgetBar, paymentsIn, rangeLabel, whenLabel } from '#lib/trips/trips.ts';

	const id = $derived(Number(page.params.id));
	const t = $derived<any>(store.trips.find((x: any) => x.id === id) ?? null);
	const year = new Date().getFullYear();
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(Number(n) || 0)));
	const nameOf = (x: any) => M.transactionDisplayName(x, store.merchantNames);
	const colorOf = (name: string) => store.categories.find((c: any) => c.name === name)?.color || 'var(--dim-4)';

	// ---- tabs (phone); wide screens show everything
	type Tab = 'overview' | 'payments' | 'rules';
	const tab = $derived<Tab>((['overview', 'payments', 'rules'].includes(page.url.searchParams.get('tab') ?? '') ? page.url.searchParams.get('tab') : 'overview') as Tab);
	function go(next: Tab, cat = '') {
		catFilter = cat;
		selecting = false;
		const u = new URL(page.url.href);
		if (next === 'overview') u.searchParams.delete('tab');
		else u.searchParams.set('tab', next);
		goto(u, { replaceState: true });
		window.scrollTo({ top: 0 });
	}
	const show = (x: Tab) => store.wide || tab === x;

	// ---- payments
	let catFilter = $state('');
	const rows = $derived<any[]>(t ? store.transactions.filter((x: any) => x.tripId === t.id).sort((a: any, b: any) => b.date.localeCompare(a.date)) : []);
	const shown = $derived(catFilter ? rows.filter((x: any) => (x.category || 'Uncategorized') === catFilter) : rows);
	const days = $derived.by(() => {
		const m = new Map<string, any[]>();
		for (const x of shown) m.set(x.date, [...(m.get(x.date) ?? []), x]);
		return [...m.entries()];
	});
	const leftIds = $derived(new Set<string>((t?.leftOut ?? []).map((o: any) => o.id)));
	const takenOut = $derived<any[]>(t ? paymentsIn(store.transactions, t.start, t.end).filter((x: any) => x.tripId == null && !leftIds.has(x.id)) : []);
	const leftOut = $derived<any[]>((t?.leftOut ?? []).map((o: any) => ({ ...store.transactions.find((x: any) => x.id === o.id), reason: o.reason })).filter((x: any) => x.id));
	let showOut = $state(false);
	let showLeft = $state(false);
	const tripCats = $derived((t?.byCategory ?? []).filter((c: any) => c.kind === 'trip'));
	const alsoCats = $derived((t?.byCategory ?? []).filter((c: any) => c.kind !== 'trip'));
	const current = $derived(store.wide && store.openId ? (rows.find((x: any) => x.id === store.openId) ?? null) : null);
	const b = $derived(t ? budgetBar(t.total, t.budget) : { pct: 0, tone: 'none' as const });
	const outside = (x: any) => t && (x.date < t.start || x.date > t.end);

	// select to take out (several at once)
	let selecting = $state(false);
	let chosen = $state<Record<string, boolean>>({});
	const nChosen = $derived(Object.values(chosen).filter(Boolean).length);
	async function takeOut() {
		for (const [tid, on] of Object.entries(chosen)) if (on) await store.removeFromTrip(t.id, tid);
		chosen = {};
		selecting = false;
	}

	// ---- rules: categories that never count
	let addingNever = $state(false);
	const allCats = $derived([...new Set<string>(store.transactions.map((x: any) => x.category).filter(Boolean))].sort());

	// ---- add payments: 6 months before, 2 weeks after; a search looks at every date
	let adding = $state(false);
	let q = $state('');
	let quick = $state('');
	let picked = $state<Record<string, boolean>>({});
	const QUICK = [['', 'All'], ['Travel', 'Travel'], ['Transport', 'Transport'], ['Food Out', 'Food'], ['Entertainment', 'Fun'], ['Shopping', 'Shopping']];
	const never = $derived(new Set<string>(store.tripNever.map((c: string) => c.toLowerCase())));
	const around = $derived.by(() => {
		if (!t || !adding) return [];
		const lo = addDays(t.start, -183), hi = addDays(t.end, 14);
		const s = q.trim().toLowerCase();
		const num = Number(s.replace(/[₹,\s]/g, ''));
		return store.transactions
			.filter((x: any) => x.amount < 0 && !x.transferId && !x.transferSelf && x.refundOf === undefined && !x.recurring && !never.has(String(x.category || '').toLowerCase()))
			.filter((x: any) => x.tripId == null || (x.tripId === t.id && picked[x.id]))
			.filter((x: any) => (s ? true : x.date >= lo && x.date <= hi) && !(x.date >= t.start && x.date <= t.end && !picked[x.id]))
			.filter((x: any) => !quick || x.category === quick)
			.filter((x: any) => !s || nameOf(x).toLowerCase().includes(s) || String(x.category || '').toLowerCase().includes(s)
				|| String(x.merchant || '').toLowerCase().includes(s) || String(store.txnNotes[x.id] || '').toLowerCase().includes(s)
				|| (Number.isFinite(num) && num > 0 && Math.abs(Math.abs(x.amount) - num) < 1))
			.sort((a: any, b2: any) => b2.date.localeCompare(a.date))
			.slice(0, 150);
	});
	const aroundByMonth = $derived.by(() => {
		const m = new Map<string, any[]>();
		for (const x of around) m.set(x.date.slice(0, 7), [...(m.get(x.date.slice(0, 7)) ?? []), x]);
		return [...m.entries()];
	});
	const nPicked = $derived(Object.values(picked).filter(Boolean).length);
	function pickToggle(x: any, on: boolean) {
		picked = { ...picked, [x.id]: on };
		if (on) store.addToTrip(t.id, x.id);
		else store.removeFromTrip(t.id, x.id);
	}
	const closeAdd = () => { adding = false; q = ''; quick = ''; picked = {}; };

	// ---- edit / delete
	let editing = $state(false);
	let menu = $state(false);
	let armDelete = $state(false);
	async function del() {
		if (!armDelete) { armDelete = true; setTimeout(() => (armDelete = false), 3000); return; }
		await store.deleteTrip(t.id);
		goto('/trips');
	}
</script>

<svelte:head><title>{t ? t.name : 'Trip'} · pennywise</title></svelte:head>

{#snippet tiles(list: any[])}
	<ul class="tiles">
		{#each list as c (c.category)}
			{@const cb = budgetBar(c.amount, c.budget)}
			<li>
				<button class="tile" use:press onclick={() => (store.wide ? (catFilter = catFilter === c.category ? '' : c.category) : go('payments', c.category))} class:on={store.wide && catFilter === c.category}>
					<span class="tn"><i style="background:{colorOf(c.category)}"></i>{c.category}</span>
					<span class="tv">{r(c.amount)}</span>
					{#if c.budget != null}
						<span class="tb {cb.tone}">of {r(c.budget)}</span>
						<span class="tbar"><span class={cb.tone} style="width:{cb.pct * 100}%"></span></span>
					{:else}
						<span class="tb">{Math.round((c.amount / Math.max(1, t.total)) * 100)}% of the trip</span>
						<span class="tbar"><span class="plain" style="width:{Math.min(100, (c.amount / Math.max(1, t.total)) * 100)}%; background:{colorOf(c.category)}"></span></span>
					{/if}
				</button>
			</li>
		{/each}
	</ul>
{/snippet}

<main class="pw-page trip" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	{#if !t}
		<p class="empty">{store.snap ? 'This trip is not there any more.' : 'Loading…'} <a href="/trips">All trips</a></p>
	{:else}
		<div class="sticky">
			<header class="top">
				{#if store.wide}<a class="icon-btn" href="/trips" aria-label="All trips"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg></a>{/if}
				<div class="ttl">
					<span class="eyebrow">{rangeLabel(t.start, t.end, year)}. {whenLabel(t)}</span>
					<h1 class="pw-title">{t.name}</h1>
					{#if t.place}<p class="meta">{t.place}</p>{/if}
				</div>
				<span class="pw-tag" class:accent={t.status === 'now'}>{t.status === 'now' ? 'On now' : t.status === 'planned' ? 'Planned' : 'Done'}</span>
				<div class="menu-wrap">
					<button class="icon-btn" aria-label="More" aria-expanded={menu} onclick={() => (menu = !menu)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6h.01M12 12h.01M12 18h.01" /></svg></button>
					{#if menu}
						<div class="menu" role="menu">
							<button role="menuitem" onclick={() => { menu = false; editing = true; }}>Edit trip and budget</button>
							<button role="menuitem" class="danger" onclick={del}>{armDelete ? 'Tap again to delete' : 'Delete trip'}</button>
						</div>
					{/if}
				</div>
			</header>
			{#if !store.wide}
				<div class="tabs" role="tablist" aria-label="Trip" use:glide={{ active: 'button.on', radius: '999px' }}>
					<button role="tab" aria-selected={tab === 'overview'} class:on={tab === 'overview'} onclick={() => go('overview')}>Overview</button>
					<button role="tab" aria-selected={tab === 'payments'} class:on={tab === 'payments'} onclick={() => go('payments')}>Payments <span class="n">{rows.length}</span></button>
					<button role="tab" aria-selected={tab === 'rules'} class:on={tab === 'rules'} onclick={() => go('rules')}>Rules</button>
				</div>
			{/if}
		</div>

		<div class="cols">
			<div class="col">
				{#if show('overview')}
					<!-- money -->
					<section in:rise={{ y: 6, duration: 200 }} class="card hero spentcard">
						<span class="eyebrow">Spent</span>
						<div class="big"><span class="display">{r(t.total)}</span>{#if t.budget}<span class="of">of {r(t.budget)}</span>{/if}</div>
						{#if t.budget}
							<div class="bar {b.tone}"><span style="width:{b.pct * 100}%"></span></div>
							<p class="line {b.tone}">
								{#if t.overBudget}<b>{r(-t.left)} over budget</b>
								{:else if t.status === 'now'}<b>{r(t.left)} left</b>, about <b>{r(t.perDayLeft)}</b> a day for {t.daysLeft} {t.daysLeft === 1 ? 'day' : 'days'}
								{:else if t.status === 'planned'}<b>{r(t.left)} to spend</b>, about {r(t.budget / t.days)} a day
								{:else}<b>{r(t.left)} under budget</b>{/if}
							</p>
						{:else}
							<p class="line">{t.count ? `${r(t.perDaySpent)} a day.` : 'Nothing spent yet.'} <button class="link" onclick={() => (editing = true)}>Set a budget</button></p>
						{/if}
					</section>

					{#if t.byCategory.length}
						<section class="card">
							<div class="head"><h2>Trip costs</h2><button class="link" onclick={() => (editing = true)}>Budgets</button></div>
							{#if tripCats.length}{@render tiles(tripCats)}{:else}<p class="hint">No travel, stay or food yet.</p>{/if}
							{#if alsoCats.length}
								<div class="head also"><h2>Also bought on the trip <span class="n">{r(t.alsoTotal)}</span></h2></div>
								<p class="hint">Counted in the trip, not travel costs. Take any out that were not for the trip.</p>
								{@render tiles(alsoCats)}
							{/if}
						</section>
					{:else}
						<section class="card empty-card">
							<p>{t.status === 'planned' ? 'Payments on the trip dates will join as they happen.' : 'No payments yet.'}</p>
							<button class="btn primary" use:press onclick={() => (adding = true)}>Add tickets or bookings</button>
						</section>
					{/if}
				{/if}

				{#if show('rules')}
					<section in:rise={{ y: 6, duration: 200 }} class="card">
						<div class="head"><h2>Never counted in trips</h2><button class="link" onclick={() => (addingNever = !addingNever)}>{addingNever ? 'Done' : 'Change'}</button></div>
						<p class="hint">Payments in the trip dates join it by themselves, except these. You can still add any payment by hand.</p>
						<div class="nchips">
							{#each store.tripNever as c (c)}
								<span class="nchip">{c}{#if addingNever}<button aria-label="Count {c} in trips again" onclick={() => store.setTripNever(c, false)}>×</button>{/if}</span>
							{/each}
							<span class="nchip rec">Recurring payments</span>
							{#if addingNever}
								<select onchange={(e) => { const v = e.currentTarget.value; if (v) store.setTripNever(v, true); e.currentTarget.value = ''; }} aria-label="Add a category">
									<option value="">Add a category</option>
									{#each allCats.filter((c) => !store.tripNever.some((n) => n.toLowerCase() === c.toLowerCase())) as c (c)}<option value={c}>{c}</option>{/each}
								</select>
							{/if}
						</div>
						{#if leftOut.length}
							<button class="link quiet" onclick={() => (showLeft = !showLeft)}>{showLeft ? 'Hide' : 'Show'} the {leftOut.length} left out in these dates</button>
							{#if showLeft}
								{#each leftOut as x (x.id)}<PickRow t={x} checked={false} onchange={(on) => on && store.addToTrip(t.id, x.id)} />{/each}
							{/if}
						{/if}
					</section>
				{/if}
			</div>

			{#if show('payments')}
				<div class="col pay-col" class:with-side={!!current}>
					<section in:rise={{ y: 6, duration: 200 }} class="card">
						<div class="head">
							<h2>Payments <span class="n">{shown.length}</span></h2>
							<span class="acts">
								{#if rows.length}<button class="link" onclick={() => { selecting = !selecting; chosen = {}; }}>{selecting ? 'Cancel' : 'Select'}</button>{/if}
								{#if store.wide}<button class="btn" use:press onclick={() => (adding = true)}>Add payments</button>{/if}
							</span>
						</div>
						{#if catFilter}<button class="fchip" onclick={() => (catFilter = '')} aria-label="Show all categories">{catFilter}<span aria-hidden="true">×</span></button>{/if}
						{#if rows.length === 0}
							<p class="hint">{t.status === 'planned' ? 'Payments on the trip dates will show up here as they happen.' : 'No payments in these dates yet.'} Add tickets or hotels paid earlier with <b>Add</b>.</p>
						{/if}
						{#each days as [day, list] (day)}
							<h3 class="day">{M.dateGroupLabel(day, store.today)}</h3>
							{#each list as x (x.id)}
								<div class="trow" class:sel={selecting}>
									{#if selecting}<label class="chk"><input type="checkbox" checked={!!chosen[x.id]} onchange={(e) => (chosen = { ...chosen, [x.id]: e.currentTarget.checked })} aria-label="Select {nameOf(x)}" /></label>{/if}
									<div class="tr-main">{#if outside(x)}<span class="byhand">added by hand</span>{/if}<TxnRow t={x} /></div>
								</div>
							{/each}
						{/each}
						{#if takenOut.length}
							<button class="link quiet" onclick={() => (showOut = !showOut)}>{showOut ? 'Hide' : 'Show'} the {takenOut.length} you took out</button>
							{#if showOut}
								{#each takenOut as x (x.id)}<PickRow t={x} checked={false} onchange={(on) => on && store.addToTrip(t.id, x.id)} />{/each}
							{/if}
						{/if}
					</section>
					{#if current}
						<aside class="card sidepanel">{#key current.id + (store.editId ?? '')}<RowPanel t={current} side />{/key}</aside>
					{/if}
				</div>
			{/if}
		</div>

		<!-- phone: one action at hand -->
		{#if !store.wide && tab === 'payments'}
			{#if selecting}
				<div class="dock">
					<span>{nChosen ? `${nChosen} selected` : 'Tap the ones that were not for the trip'}</span>
					<button class="btn danger" disabled={!nChosen} onclick={takeOut}>Take out</button>
				</div>
			{:else}
				<button class="fab" use:press onclick={() => (adding = true)} aria-label="Add payments"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>Add</button>
			{/if}
		{/if}
	{/if}
</main>

{#if editing && t}<PlanSheet trip={t} onclose={() => (editing = false)} />{/if}

{#if adding && t}
	<Sheet title="Add payments" sub="Tickets, hotels and bookings paid before or after the trip" onclose={closeAdd}>
		<div class="addtop">
			<input class="search" type="search" placeholder="Search by name, amount or note" bind:value={q} aria-label="Search payments" />
			<div class="qchips">
				{#each QUICK as [v, label] (v)}<button class:on={quick === v} onclick={() => (quick = v)}>{label}</button>{/each}
			</div>
			<p class="hint">{q.trim() ? `${around.length}${around.length === 150 ? ' or more' : ''} matches from every date.` : 'Showing 6 months before the trip and 2 weeks after. Search to look further back.'}</p>
		</div>
		{#each aroundByMonth as [month, list] (month)}
			<h3 class="day">{M.monthLabel(month)}</h3>
			{#each list as x (x.id)}<PickRow t={x} checked={!!picked[x.id]} onchange={(on) => pickToggle(x, on)} />{/each}
		{/each}
		{#if around.length === 0}<p class="hint">Nothing found. Investments, rent and recurring payments are not listed.</p>{/if}
		{#snippet foot()}<span class="grow">{nPicked ? `${nPicked} added to ${t.name}` : 'Tap a payment to add it'}</span><button class="btn primary" onclick={closeAdd}>Done</button>{/snippet}
	</Sheet>
{/if}

<style>
	.trip { max-width: 1240px; padding-bottom: var(--s-10); }
	.trip:not(.wide) { padding: 0 var(--s-3) 96px; gap: var(--s-3); }
	svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
	.empty { color: var(--dim-2); padding: var(--s-6) 0; }
	.empty a { color: var(--accent-text); font-weight: 700; }

	/* header + tabs stay at the top while scrolling */
	.sticky { position: sticky; top: 0; z-index: 20; margin: 0 calc(-1 * var(--s-3)); padding: 0 var(--s-3); background: var(--bg); }
	.wide .sticky { position: static; margin: 0; padding: 0; }
	.top { display: flex; align-items: flex-end; gap: var(--s-3); padding: var(--s-3) 0 var(--s-2); }
	.wide .top { align-items: center; }
	.ttl { flex: 1; min-width: 0; display: grid; gap: var(--s-1); }
	.ttl .pw-title { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.trip:not(.wide) .pw-title { font-size: var(--t-xl); }
	.meta { margin: 0; color: var(--dim-2); font-size: var(--t-sm); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.top .pw-tag { flex: none; }
	.icon-btn { display: grid; place-items: center; width: 44px; height: 44px; border: 0; border-radius: var(--radius-pill); background: var(--fill-selected); color: var(--fg); cursor: pointer; flex: none; }
	.icon-btn:hover { background: var(--fill-pressed); }
	.icon-btn:focus-visible, .tile:focus-visible, .tabs button:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	.wide .icon-btn { width: 40px; height: 40px; }
	.menu-wrap { position: relative; }
	.menu { position: absolute; right: 0; top: 50px; z-index: 30; display: grid; min-width: 220px; padding: 6px; border-radius: var(--radius); background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45), 0 2px 8px rgb(0 0 0 / .3); }
	.menu button { height: 44px; padding: 0 12px; border: 0; border-radius: var(--radius-sm); background: none; color: var(--fg); font: inherit; font-size: 14px; text-align: left; cursor: pointer; }
	.menu button:hover { background: var(--fill-hover); }
	.danger { color: var(--debit) !important; }
	.tabs { display: flex; gap: 2px; padding: 3px; margin-bottom: var(--s-2); border-radius: var(--radius-pill); background: var(--surface); box-shadow: inset 0 0 0 1px var(--line); --glide-bg: var(--accent); }
	.tabs button { position: relative; z-index: 1; flex: 1; height: 40px; border: 0; border-radius: var(--radius-pill); background: none; color: var(--dim-1); font: inherit; font-size: 13px; font-weight: 700; cursor: pointer; }
	.tabs button.on { color: var(--on-accent); }
	.tabs button.on .n { color: inherit; opacity: 0.75; }

	.cols { display: grid; gap: var(--s-3); }
	.wide .cols { grid-template-columns: minmax(320px, 400px) minmax(0, 1fr); align-items: start; gap: var(--section-gap); }
	.col { display: grid; gap: var(--s-3); align-content: start; min-width: 0; }
	.pay-col.with-side { grid-template-columns: minmax(0, 1fr) 360px; align-items: start; }
	.head { display: flex; justify-content: space-between; align-items: center; gap: 10px; min-height: 36px; }
	.head.also { margin-top: var(--s-4); padding-top: var(--s-3); border-top: 1px solid var(--sep); }
	h2 { margin: 0; font-size: var(--t-md); font-weight: 750; color: var(--fg); }
	.n { color: var(--dim-3); font-weight: 500; }
	.acts { display: flex; align-items: center; gap: var(--s-3); }
	.hint { color: var(--dim-2); font-size: 13px; margin: 6px 0; }

	.spentcard { display: grid; gap: var(--s-2); }
	.big { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px; }
	.of { color: var(--dim-2); font-size: var(--t-md); font-weight: 600; }
	.bar { height: 8px; border-radius: var(--radius-pill); background: var(--track); overflow: hidden; }
	.bar span { display: block; height: 100%; border-radius: inherit; background: var(--credit); transition: width 400ms var(--ease-out); }
	.bar.near span { background: var(--pending); }
	.bar.over span { background: var(--debit); }
	.line { margin: 0; font-size: 13px; color: var(--dim-1); }
	.line b { color: var(--fg); }
	.line.over b { color: var(--debit); }
	.empty-card { display: grid; gap: 10px; justify-items: start; }
	.empty-card p { margin: 0; color: var(--dim-1); }

	/* category tiles: two per row on the phone */
	.tiles { list-style: none; margin: 6px 0 0; padding: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
	.tile { display: grid; gap: 4px; width: 100%; min-height: 76px; padding: 10px 12px; border: 0; border-radius: var(--radius); background: var(--sunken); color: var(--fg); font: inherit; text-align: left; cursor: pointer; transition: background var(--t-fast); }
	.tile:hover { background: var(--fill-hover); }
	.tile.on { background: var(--row-selected); box-shadow: inset 0 0 0 1px var(--accent); }
	.tn { display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 600; color: var(--dim-1); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
	.tn i { flex: none; width: 8px; height: 8px; border-radius: 50%; }
	.tv { font-family: var(--mono); font-size: var(--t-md); font-weight: 700; letter-spacing: -0.01em; font-variant-numeric: tabular-nums; }
	.tb { font-size: 11px; color: var(--dim-2); }
	.tb.over { color: var(--debit); }
	.tbar { height: 4px; border-radius: 2px; background: var(--track); overflow: hidden; }
	.tbar span { display: block; height: 100%; border-radius: 2px; background: var(--credit); }
	.tbar span.near { background: var(--pending); }
	.tbar span.over { background: var(--debit); }

	/* payments */
	.day { margin: var(--s-4) 0 2px; font-size: var(--t-label); letter-spacing: 0.06em; text-transform: uppercase; color: var(--dim-3); font-weight: 700; }
	.trow { display: grid; grid-template-columns: minmax(0, 1fr); }
	.trow.sel { grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: 4px; }
	.chk { display: grid; place-items: center; width: 44px; height: 52px; cursor: pointer; }
	.chk input { width: 20px; height: 20px; margin: 0; accent-color: var(--debit); }
	.tr-main { min-width: 0; position: relative; }
	.byhand { position: absolute; right: 8px; bottom: 2px; z-index: 1; font-size: 10px; color: var(--dim-3); pointer-events: none; }
	.fchip { display: inline-flex; align-items: center; gap: 6px; min-height: 36px; padding: 0 14px; margin: 4px 0; border: 0; border-radius: var(--radius-pill); background: var(--accent-container); color: var(--accent-text); font: inherit; font-size: 12px; font-weight: 700; cursor: pointer; }
	.sidepanel { position: sticky; top: 16px; max-height: calc(100vh - 32px); overflow: auto; }

	/* rules */
	.nchips { display: flex; flex-wrap: wrap; gap: 6px; margin: 6px 0; align-items: center; }
	.nchip { display: inline-flex; align-items: center; gap: 2px; min-height: 32px; padding: 0 4px 0 12px; border-radius: var(--radius-pill); background: var(--chip); font-size: 12px; font-weight: 600; }
	.nchip.rec { color: var(--dim-2); padding-right: 12px; }
	.nchip button { display: grid; place-items: center; width: 32px; height: 32px; border: 0; border-radius: 50%; background: none; color: var(--dim-2); font-size: 16px; cursor: pointer; padding: 0; }
	.nchip button:hover { background: var(--fill-hover); color: var(--debit); }
	.nchips select { min-height: 36px; padding: 0 12px; border: 0; border-radius: var(--radius-pill); background: var(--fill-selected); color: var(--fg); font: inherit; font-size: 12px; font-weight: 700; }

	/* phone actions */
	.fab { position: fixed; z-index: 25; right: 16px; bottom: calc(var(--tabbar-h, 72px) + 16px); display: inline-flex; align-items: center; gap: 6px; height: 52px; padding: 0 22px 0 18px; border: 0; border-radius: var(--radius-pill); background: var(--accent); color: var(--on-accent); font: inherit; font-size: 15px; font-weight: 700; box-shadow: 0 8px 24px rgb(0 0 0 / .4); cursor: pointer; }
	.fab:focus-visible { outline: 2px solid var(--focus); outline-offset: 3px; }
	.dock { position: fixed; z-index: 25; left: 12px; right: 12px; bottom: calc(var(--tabbar-h, 72px) + 12px); display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 8px 8px 16px; border-radius: var(--radius-pill); background: var(--raised); box-shadow: 0 12px 40px rgb(0 0 0 / .45); font-size: 13px; color: var(--dim-1); }

	/* add sheet */
	.addtop { position: sticky; top: -4px; z-index: 2; margin: 0 -20px; padding: 4px 20px 6px; background: var(--raised); }
	.search { width: 100%; box-sizing: border-box; height: 44px; padding: 0 16px; border: 0; border-radius: var(--radius-pill); background: var(--surface); color: var(--fg); font: inherit; font-size: 15px; }
	.search:focus { outline: none; box-shadow: 0 0 0 2px var(--focus); }
	.qchips { display: flex; gap: 6px; margin-top: 8px; overflow-x: auto; scrollbar-width: none; }
	.qchips button { flex: none; min-height: 36px; padding: 0 14px; border: 0; border-radius: var(--radius-pill); background: var(--chip); color: var(--fg); font: inherit; font-size: 12px; font-weight: 600; cursor: pointer; }
	.qchips button.on { background: var(--accent-container); color: var(--accent-text); }

	.link { border: 0; background: none; padding: 0; color: var(--accent-text); font: inherit; font-size: 13px; font-weight: 700; cursor: pointer; min-height: 44px; }
	.link.quiet { margin-top: 10px; color: var(--dim-2); font-weight: 600; }
	.btn.danger { background: var(--debit-container); color: var(--debit); }
	.grow { flex: 1; align-self: center; color: var(--dim-2); font-size: 12px; }
	@media (prefers-reduced-motion: reduce) { .bar span { transition: none; } }
</style>
