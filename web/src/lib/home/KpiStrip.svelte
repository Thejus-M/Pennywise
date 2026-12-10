<script lang="ts">
	import Precise, { exactBalances, exactRupees } from '#lib/ui/Precise.svelte';
	// The month in ten figures, two rows of five (Miller: one glance per row),
	// with the month switcher at the left. Numbers count to new values.
	import { store, M } from '#lib/store.svelte.ts';
	import { cardBillsInPeriod, fyOf, inPeriod, isFy, isMonth, isRange, rangeOf, periodName, periodRange, periodSummary, shiftPeriod, shiftYm, spentToDay, transfersOut } from '#lib/insights.ts';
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
	// Credit cards: the bills made in the period (bank figure, or worked out from the cycle's rows for an
	// older one), and what is spent on the cards since their last bill (live, the whole open cycle).
	const made = $derived(cardBillsInPeriod(store.cardList, store.transactions, ym, store.today));
	const madeTip = $derived(made.bills.map((b) => `${b.name || '••' + b.last4}  ${b.closed}  ${r(b.amount)}${b.exact ? '' : '  (worked out)'}`).join('\n'));
	// the nearest due date of a bill still to pay, for the To pay tile
	const dueBy = $derived(store.cardList.filter((c: any) => M.billParts(c).payNow > 0 && c.dueDate).map((c: any) => String(c.dueDate)).sort()[0] ?? '');
	const shortDate = (d: string) => (d ? Number(d.slice(8, 10)) + ' ' + ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'][Number(d.slice(5, 7)) - 1] : '');
	const r = (n: number) => '₹' + M.formatGrouped(Math.round(Math.abs(n)));
	const pct = (n: number) => Math.round(n) + '%';
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && calOpen) calOpen = false; }} />

<header class="strip">
	<div class="month">
		<button class="nav hit" aria-label={'Previous ' + navWord} use:press onclick={() => (store.homeMonth = shiftPeriod(ym, -1))}><Icon name="left" /></button>
		<div class="mname">
			<span class="seg" role="group" aria-label="Period" use:glide={{ active: 'button.on', radius: '8px' }}>
				<button class="hit" class:on={isMonth(ym)} aria-pressed={isMonth(ym)} onclick={toMonth}>Month</button>
				<button class="hit" class:on={fy} aria-pressed={fy} title="Financial year, April to March" onclick={toFy}>FY</button>
				<button class="hit" class:on={range} aria-pressed={range} aria-expanded={calOpen} title="Any first and last day" bind:this={rangeBtn} onclick={openRange}>Range</button>
			</span>
			<span class="title-wrap">{#key ym}<span class="title" in:rise={{ x: dir * 18, y: 0, duration: 300 }}>{periodName(ym)}</span>{/key}</span>
		</div>
		<button class="nav hit" aria-label={'Next ' + navWord} disabled={isNow} use:press onclick={() => (store.homeMonth = shiftPeriod(ym, 1))}><Icon name="right" /></button>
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

	<div style="--i: 0" class:stagger-in={intro} class="kpi main">
		<span class="label">Spent</span>
		<span class="v" use:countUp={{ value: ms.spent, format: r }}></span>
		{#if pace !== null}<span class="sub" class:up={pace > 0.05} class:down={pace < -0.05}>{pace > 0 ? '+' : ''}{Math.round(pace * 100)}% vs last month</span>{/if}
		{#if moved > 0}<button class="sub excl hit" title="Money moved between your own accounts is not spending. Click to see those rows." onclick={showTransfers}>excl. <span class="num">{r(moved)}</span> transfers</button>{/if}
		{#if ms.trips > 0}<a class="sub excl hit" href="/trips" title="Trips are counted apart from everyday spending">excl. <span class="num">{r(ms.trips)}</span> trips</a>{/if}
	</div>
	<div style="--i: 1" class:stagger-in={intro} class="kpi">
		<span class="label">Money in</span>
		<span class="v" use:countUp={{ value: ms.income, format: r }}></span>
	</div>
	<div style="--i: 2" class:stagger-in={intro} class="kpi">
		<span class="label">Net</span>
		<span class="v" use:countUp={{ value: ms.net, format: (n) => (n < 0 ? '-' : '+') + r(n) }}></span>
	</div>
	<div style="--i: 3" class:stagger-in={intro} class="kpi">
		<span class="label">Refunded</span>
		<span class="v" use:countUp={{ value: ms.refunded, format: r }}></span>
		<span class="sub" title="A refund is neither money in nor spending. It and the refunded part of its purchase are left out">not counted</span>
	</div>
	<a style="--i: 4" class:stagger-in={intro} class="kpi link lift-on-hover" href="/bills">
		<span class="label">To pay</span>
		<span class="v" class:debit={store.billsDue > 0} use:countUp={{ value: store.billsDue, format: r }}></span>
		{#if store.billsDue > 0}{#if dueBy}<span class="sub">by {shortDate(dueBy)}</span>{/if}{:else}<span class="sub">nothing due</span>{/if}
	</a>
	<a style="--i: 5" class:stagger-in={intro} class="kpi link lift-on-hover" href="/bills" title={madeTip || 'No card bill was made in this ' + navWord}>
		<span class="label">Bills made</span>
		<span class="v" use:countUp={{ value: made.total, format: (n) => (made.exact ? '' : '≈ ') + r(n) }}></span>
		<span class="sub">{made.bills.length ? `${made.bills.length} card bill${made.bills.length > 1 ? 's' : ''}${made.exact ? '' : ' · worked out'}` : 'none this ' + navWord}</span>
	</a>
	<a style="--i: 6" class:stagger-in={intro} class="kpi link lift-on-hover" href="/bills" title="Spent on credit cards since each card's last bill: it goes on the next bill">
		<span class="label">Not billed yet</span>
		{#if isNow}
			<span class="v" use:countUp={{ value: store.billsNext, format: r }}></span>
			<span class="sub">on cards, since last bill</span>
		{:else}
			<span class="v not-money" style="color: var(--dim-3)">—</span>
			<span class="sub">only for now</span>
		{/if}
	</a>
	<a style="--i: 7" class:stagger-in={intro} class="kpi link lift-on-hover" href="/bills">
		<span class="label">Credit used</span>
		<span class="v" class:debit={used >= 50} class:pending={used >= 30 && used < 50}>{pct(used)}</span>
		<span class="meter"><span class="grow-x" style="width: {Math.min(100, used)}%"></span></span>
	</a>
	<a style="--i: 8" class:stagger-in={intro} class="kpi link lift-on-hover" href="/accounts">
		<span class="label">Cash in banks</span>
		<Precise exact={exactBalances(store.balances.filter((b: any) => b.accountType !== 'credit')) + '\n' + 'total   ' + exactRupees(cash)}><span class="v bal" use:countUp={{ value: cash, format: r }}></span></Precise>
	</a>
	<a style="--i: 9" class:stagger-in={intro} class="kpi link lift-on-hover" href="/transactions" title="Start a review run (R)" onclick={() => (store.toReview ? store.startReview() : store.showReview())}>
		<span class="label">To review</span>
		<span class="v not-money" class:accent={store.toReview > 0}>{store.toReview}</span>
		<span class="sub">{store.dupes.length ? `${store.dupes.length} possible cop${store.dupes.length > 1 ? 'ies' : 'y'}` : store.toReview ? 'rows to check' : 'all done'}</span>
	</a>
</header>

<style>
	:global(.calscrim) { position: fixed; inset: 0; z-index: 60; border: 0; background: transparent; }
	:global(.calpop) { position: fixed; z-index: 61; padding: 16px; border-radius: 16px; background: var(--raised); box-shadow: 0 12px 32px rgb(0 0 0 / 0.3); width: 320px; }
	.strip {
		position: relative;
		display: grid;
		/* the month switcher, then ten figures in two rows of five */
		grid-template-columns: auto repeat(5, minmax(0, 1fr));
		gap: 1px;
		border-radius: 16px;
		overflow: hidden;
		background: var(--sep);
	}
	.strip > * {
		background: var(--surface);
		padding: 12px 16px;
		min-width: 0;
	}
	.month {
		grid-row: span 2;
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 8px 8px;
	}
	.mname {
		display: grid;
		min-width: 120px;
		text-align: center;
	}
	.title-wrap {
		display: grid;
		overflow: hidden;
	}
	.title-wrap > .title {
		grid-area: 1 / 1;
	}
	.title {
		font-size: 15px;
		font-weight: 600;
	}
	.seg {
		display: inline-flex;
		justify-content: center;
		gap: 2px;
	}
	.seg button {
		padding: 1px 8px;
		border-radius: 8px;
		font-size: 11px;
		font-weight: 600;
		color: var(--dim-3);
	}
	.seg button.on {
		color: var(--accent-text);
		transition: color var(--t-mid) var(--ease-out);
	}
	@media (max-width: 899px) {
		.seg button {
			padding: 8px 12px;
			font-size: 13px;
		}
	}
	.nav {
		width: 28px;
		height: 28px;
		border-radius: 8px;
		display: grid;
		place-items: center;
		color: var(--dim-1);
	}
	.nav:hover:not(:disabled) {
		background: var(--fill-hover);
	}
	.nav:disabled {
		opacity: 0.3;
	}
	.kpi {
		display: grid;
		align-content: start;
		gap: 1px;
		text-decoration: none;
		color: inherit;
		transition: background-color var(--t-fast) var(--ease-out);
	}
	.kpi.link:hover {
		background: var(--raised);
	}
	.label {
		font-size: 11px;
		font-weight: 600;
		color: var(--dim-3);
		white-space: nowrap;
	}
	.v {
		font-size: 18px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		letter-spacing: 0;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	.main .v {
		font-size: 22px;
		color: var(--accent-text);
	}
	/* cash carries .bal for the hide mode; same face as the other figures */
	.v.bal {
		font-family: var(--sans);
	}
	.sub {
		font-size: 11px;
		color: var(--dim-2);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}
	/* Wraps instead of cutting the word (QA R1-14). */
	.excl {
		white-space: normal;
		overflow: visible; /* the 44 px .hit area must not be clipped (QA R2-5) */
		padding: 0;
		background: none;
		border: 0;
		text-align: left;
		cursor: pointer;
	}
	.excl:hover {
		color: var(--fg);
		text-decoration: underline;
	}
	.sub.up {
		color: var(--debit);
	}
	.sub.down {
		color: var(--credit);
	}
	.meter {
		display: block;
		height: 4px;
		margin-top: 4px;
		border-radius: 4px;
		background: var(--track);
		overflow: hidden;
	}
	.meter span {
		display: block;
		height: 100%;
		background: currentColor;
		color: var(--accent);
	}
	/* Phones (Insights page): two figures a row, the month switcher on top. */
	@media (max-width: 899px) {
		.strip {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
		.month {
			grid-column: span 2;
			grid-row: auto;
			justify-content: space-between;
		}
		.nav {
			width: 44px;
			height: 44px;
		}
		.strip > * {
			padding: 12px 16px;
		}
	}
</style>
