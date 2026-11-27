<script lang="ts">
	// The month in eight figures (Miller: one glance, no more than 7 ± 2),
	// with the month switcher at the left. Numbers count to new values.
	import { store, M } from '#lib/store.svelte.ts';
	import { fyOf, inPeriod, isFy, isMonth, isRange, rangeOf, periodName, periodRange, periodSummary, shiftPeriod, shiftYm, spentToDay, transfersOut } from '#lib/insights.ts';
	import { goto } from '$app/navigation';
	import { countUp, press, glide, firstTime, rise, popIn } from '#lib/motion.ts';
	import Icon from '#lib/ui/Icon.svelte';
	import RangeCalendar from '#lib/ui/RangeCalendar.svelte';
	import Sheet from '#lib/split/Sheet.svelte';
	import { portal } from '#lib/portal.ts';

	const ym = $derived(store.homeMonth);
	// Motion: tiles rise in one by one the first time; stepping months
	// slides the month name the way you moved (secondary action: every
	// figure counts to its new value).
	const intro = firstTime('kpi-strip');
	let dir = $state(0);
	let lastYm = '';
	$effect(() => {
		const now = ym;
		if (lastYm) dir = now > lastYm ? 1 : now < lastYm ? -1 : 0;
		lastYm = now;
	});
	const fy = $derived(isFy(ym));
	const range = $derived(isRange(ym));
	const isNow = $derived(range ? periodRange(ym)[1] >= store.today : ym === (fy ? fyOf(store.today) : store.today.slice(0, 7)));
	const ms = $derived(periodSummary(store.transactions, ym));
	const day = $derived(isNow ? Number(store.today.slice(8, 10)) : 31);
	const prev = $derived(!isMonth(ym) ? 0 : spentToDay(store.transactions, shiftYm(ym, -1), day));
	const pace = $derived(prev > 0 ? (ms.spent - prev) / prev : null);
	const moved = $derived(transfersOut(store.transactions, ym));
	function showTransfers() {
		const [from, to] = periodRange(ym);
		store.clearFilters();
		store.filter = M.filterWithPart(M.filterWithPeriod(store.filter, from, to), 'transfers', 'only');
		goto('/transactions');
	}
	// Month ⇄ FY: the FY that holds the month; back to this month, or the
	// FY's last month when it is a past year.
	function toFy() {
		if (!fy) store.homeMonth = fyOf(periodRange(ym)[0]);
		calOpen = false;
	}
	function toMonth() {
		calOpen = false;
		if (isMonth(ym)) return;
		store.homeMonth = inPeriod(store.today, ym) ? store.today.slice(0, 7) : periodRange(ym)[1].slice(0, 7);
	}
	// Range: any first and last day (the same calendar as the filters)
	let calOpen = $state(false);
	let dFrom = $state('');
	let dTo = $state('');
	let rangeBtn = $state<HTMLElement>();
	let popAt = $state({ x: 0, y: 0 });
	function openRange() {
		[dFrom, dTo] = range ? periodRange(ym) : ['', ''];
		const b = rangeBtn?.getBoundingClientRect();
		if (b) popAt = { x: Math.max(8, Math.min(b.left - 120, innerWidth - 340)), y: b.bottom + 8 };
		calOpen = !calOpen;
	}
	function setRange(f: string, t: string) {
		dFrom = f;
		dTo = t;
		if (f && t) store.homeMonth = rangeOf(f, t);
	}
	const navWord = $derived(fy ? 'year' : range ? 'period' : 'month');
	const cash = $derived(store.balances.filter((b: any) => b.accountType !== 'credit').reduce((s: number, b: any) => s + (b.balance || 0), 0));
	const used = $derived(store.creditTotal?.percent ?? 0);
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n)));
	const pct = (n: number) => Math.round(n) + '%';
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && calOpen) calOpen = false; }} />

<section class="strip" aria-label="The period in figures">
	<div class="head">
		<div class="when">
			<span class="seg" role="group" aria-label="Period" use:glide={{ active: 'button.on', radius: 'var(--radius-pill)' }}>
				<button class="hit" class:on={isMonth(ym)} aria-pressed={isMonth(ym)} onclick={toMonth}>Month</button>
				<button class="hit" class:on={fy} aria-pressed={fy} title="Financial year, April to March" onclick={toFy}>FY</button>
				<button class="hit" class:on={range} aria-pressed={range} aria-expanded={calOpen} title="Any first and last day" bind:this={rangeBtn} onclick={openRange}>Range</button>
			</span>
			<h2 class="pw-title title-wrap">{#key ym}<span class="title" in:rise={{ x: dir * 18, y: 0, duration: 300 }}>{periodName(ym)}</span>{/key}</h2>
		</div>
		<div class="navs">
			<button class="btn ghost nav" aria-label={'Previous ' + navWord} use:press onclick={() => (store.homeMonth = shiftPeriod(ym, -1))}><Icon name="left" /></button>
			<button class="btn ghost nav" aria-label={'Next ' + navWord} disabled={isNow} use:press onclick={() => (store.homeMonth = shiftPeriod(ym, 1))}><Icon name="right" /></button>
		</div>
	</div>
	{#if calOpen}
		{#if store.wide}
			<button class="calscrim" aria-label="Close" use:portal={true} onclick={() => (calOpen = false)}></button>
			<div class="calpop" role="dialog" aria-label="Pick a period" use:portal={true} transition:popIn={{ duration: 180, scale: 0.96 }} style="left:{popAt.x}px; top:{popAt.y}px">
				<RangeCalendar from={dFrom} to={dTo} today={store.today} onchange={setRange} ondone={() => (calOpen = false)} />
			</div>
		{:else}
			<Sheet title="Pick a period" sub="The first day, then the last" onclose={() => (calOpen = false)}>
				<RangeCalendar from={dFrom} to={dTo} today={store.today} onchange={setRange} ondone={() => (calOpen = false)} />
			</Sheet>
		{/if}
	{/if}

	<div class="body">
		<div style="--i: 0" class:stagger-in={intro} class="card hero main">
			<span class="eyebrow">Spent</span>
			<span class="display v" use:countUp={{ value: ms.spent, format: r }}></span>
			<div class="notes">
				{#if pace !== null}<span class="pw-tag" class:debit={pace > 0.05} class:credit={pace < -0.05}>{pace > 0 ? '+' : ''}{Math.round(pace * 100)}% on last month</span>{/if}
				{#if moved > 0}<button class="excl hit" title="Money moved between your own accounts is not spending. Click to see those rows." onclick={showTransfers}>Leaves out <span class="num">{r(moved)}</span> in transfers</button>{/if}
				{#if ms.trips > 0}<a class="excl hit" href="/trips" title="Trips are counted apart from everyday spending">Leaves out <span class="num">{r(ms.trips)}</span> in trips</a>{/if}
			</div>
		</div>
		<div class="tiles">
			<div style="--i: 1" class:stagger-in={intro} class="kpi">
				<span class="label">Money in</span>
				<span class="v num credit" use:countUp={{ value: ms.income, format: r }}></span>
			</div>
			<div style="--i: 2" class:stagger-in={intro} class="kpi">
				<span class="label">Net</span>
				<span class="v num" class:credit={ms.net >= 0} class:debit={ms.net < 0} use:countUp={{ value: ms.net, format: (n) => (n < 0 ? '-' : '+') + r(n) }}></span>
			</div>
			<div style="--i: 3" class:stagger-in={intro} class="kpi">
				<span class="label">Refunded</span>
				<span class="v num" use:countUp={{ value: ms.refunded, format: r }}></span>
				<span class="sub" title="A refund is neither money in nor spending. It and the refunded part of its purchase are left out">Not counted</span>
			</div>
			<a style="--i: 4" class:stagger-in={intro} class="kpi link" href="/bills">
				<span class="label">To pay</span>
				<span class="v num" class:debit={store.billsDue > 0} use:countUp={{ value: store.billsDue, format: r }}></span>
				<span class="sub"><span class="num">{r(store.billsNext)}</span> this cycle</span>
			</a>
			<a style="--i: 5" class:stagger-in={intro} class="kpi link" href="/bills">
				<span class="label">Credit used</span>
				<span class="v num" class:debit={used >= 50} class:pending={used >= 30 && used < 50} class:credit={used < 30}>{pct(used)}</span>
				<span class="meter"><span class="grow-x" style="width: {Math.min(100, used)}%"></span></span>
			</a>
			<a style="--i: 6" class:stagger-in={intro} class="kpi link" href="/accounts">
				<span class="label">Cash in banks</span>
				<span class="v num" use:countUp={{ value: cash, format: r }}></span>
			</a>
			<a style="--i: 7" class:stagger-in={intro} class="kpi link" href="/transactions" title="Start a review run (R)" onclick={() => (store.toReview ? store.startReview() : store.showReview())}>
				<span class="label">To review</span>
				<span class="v num not-money">{store.toReview}</span>
				<span class="sub">{store.dupes.length ? `${store.dupes.length} possible cop${store.dupes.length > 1 ? 'ies' : 'y'}` : store.toReview ? 'Rows to check' : 'All done'}</span>
			</a>
		</div>
	</div>
</section>

<style>
	:global(.calscrim) { position: fixed; inset: 0; z-index: 60; border: 0; background: transparent; }
	:global(.calpop) { position: fixed; z-index: 61; padding: var(--s-4); border-radius: var(--radius-card); background: var(--raised); box-shadow: 0 12px 32px rgb(0 0 0 / 0.3); width: 320px; }
	.strip {
		display: grid;
		gap: var(--s-4);
	}
	/* Page head: the period is the page title; the switcher sits above it
	   as the eyebrow row, the arrows at the right. */
	.head {
		display: flex;
		align-items: flex-end;
		justify-content: space-between;
		gap: var(--s-3) var(--s-6);
	}
	.when {
		display: grid;
		gap: var(--s-2);
		min-width: 0;
	}
	.title-wrap {
		display: grid;
		overflow: hidden;
	}
	.title-wrap > .title {
		grid-area: 1 / 1;
	}
	.seg {
		display: inline-flex;
		justify-self: start;
		gap: 2px;
		padding: 2px;
		border-radius: var(--radius-pill);
		background: var(--fill-normal);
	}
	.seg button {
		min-height: 28px;
		padding: 0 var(--s-3);
		border-radius: var(--radius-pill);
		font-size: var(--t-label);
		font-weight: 700;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--dim-2);
	}
	.seg button:hover:not(.on) {
		color: var(--fg);
	}
	.seg button.on {
		background: var(--accent);
		color: var(--on-accent);
		transition: color var(--t-mid) var(--ease-out);
	}
	.navs {
		display: flex;
		gap: var(--s-1);
	}
	.nav {
		width: var(--ctl-h);
		padding: 0;
	}
	/* Body: the one hero figure, then seven quiet figures in a grid. */
	.body {
		display: grid;
		grid-template-columns: minmax(280px, 4fr) 8fr;
		gap: var(--s-3);
	}
	.main {
		display: grid;
		align-content: center;
		gap: var(--s-2);
		min-width: 0;
	}
	.main .v {
		color: var(--fg);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.notes {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--s-1) var(--s-3);
		margin-top: var(--s-1);
	}
	.excl {
		padding: 0;
		background: none;
		border: 0;
		text-align: left;
		font-size: var(--t-xs);
		color: var(--dim-2);
		text-decoration: none;
		cursor: pointer;
	}
	.excl:hover {
		color: var(--fg);
		text-decoration: underline;
	}
	.tiles {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 1px;
		border-radius: var(--radius-card);
		overflow: hidden;
		background: var(--line);
		box-shadow: inset 0 0 0 1px var(--line);
	}
	.kpi {
		display: grid;
		align-content: start;
		gap: 2px;
		min-width: 0;
		padding: var(--s-3) var(--s-4);
		background: var(--surface);
		text-decoration: none;
		color: inherit;
		transition: background-color var(--t-fast) var(--ease-out);
	}
	.kpi.link:hover {
		background: var(--raised);
	}
	.kpi.link:focus-visible {
		outline-offset: -2px;
	}
	.label {
		font-size: var(--t-label);
		font-weight: 700;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--dim-3);
		white-space: nowrap;
	}
	.kpi .v {
		font-size: var(--t-lg);
		font-weight: 700;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.sub {
		font-size: var(--t-xs);
		color: var(--dim-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.meter {
		display: block;
		height: 8px;
		margin-top: var(--s-1);
		border-radius: var(--radius-pill);
		background: var(--track);
		overflow: hidden;
	}
	.meter span {
		display: block;
		height: 100%;
		border-radius: inherit;
		background: var(--accent);
	}
	@media (max-width: 1180px) {
		.body {
			grid-template-columns: 1fr;
		}
	}
	/* Phones (Insights page): two figures a row, 44px targets. */
	@media (max-width: 899px) {
		.tiles {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.seg button {
			min-height: 40px;
			padding: 0 var(--s-4);
		}
		.kpi {
			padding: var(--s-3) var(--s-4);
			min-height: 72px;
		}
	}
</style>
