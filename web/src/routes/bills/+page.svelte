<script lang="ts">
	import CardGap from '#lib/ui/CardGap.svelte';
	import { popIn, press } from '#lib/motion.ts';
	import { slide } from 'svelte/transition';
	import Skeleton from '#lib/ui/Skeleton.svelte';
	import Money from '#lib/ui/Money.svelte';
	// Bills, phone first: one compact card per credit card with what it owes now, what to do about it,
	// its own limit bar and the next bill; every other figure under "Details". FEATURES §5.
	import { store, M } from '#lib/store.svelte.ts';
	import { billDetails, tidy, billView, canMarkPaid } from '#lib/bills.ts';
	import BankMark from '#lib/ui/BankMark.svelte';
	import NetworkMark from '#lib/ui/NetworkMark.svelte';
	import Header from '#lib/sections/Header.svelte';
	import RecurringList from '#lib/home/RecurringList.svelte';

	const rupees = (n: number) => '₹' + M.formatGrouped(Math.round(n));
	const tone = (t: string) => (t === 'debit' ? 'var(--debit)' : t === 'credit' ? 'var(--credit)' : t === 'pending' ? 'var(--pending)' : 'var(--fg)');
	const limitTone = (p: number) => (p >= 50 ? 'var(--debit)' : p >= 30 ? 'var(--pending)' : 'var(--credit)');
	const total = $derived(store.creditTotal);
	const owedAll = $derived(store.cardList.reduce((a: number, c: any) => a + Math.max(0, M.billParts(c).owedNow || 0), 0));
	// A card with a bill to pay first, then by what it owes now.
	const cards = $derived(
		store.cardList
			.map((c: any) => {
				const paid = M.isBillPaid(c, store.bills[c.last4]);
				const parts = M.billParts(c);
				const pool = (store.creditPools ?? []).find((p: any) => (p.members ?? []).some((m: any) => m.last4 === c.last4));
				const others = pool ? pool.members.filter((m: any) => m.last4 !== c.last4).map((m: any) => '••' + m.last4) : [];
				return { c, v: billView(c, paid, store.today), parts, pool, others, cc: M.cycleClose(c) };
			})
			.sort((a: any, b: any) => (b.parts.payNow > 0 ? 1 : 0) - (a.parts.payNow > 0 ? 1 : 0) || (b.parts.owedNow || 0) - (a.parts.owedNow || 0))
	);
	let open = $state<Record<string, boolean>>({});
	// "next bill …" has its own line on the card
	const line = (v: any) => tidy(v.line2).split(' · ').filter((x: string) => !x.startsWith('next bill')).join(' · ');
</script>

<svelte:head><title>Bills · pennywise</title></svelte:head>

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="top">
		<h1>Bills</h1>
		<div class="figs">
			<div><span class="lbl">To pay</span><span class="num big" class:debit={store.billsDue > 0} class:credit={store.billsDue <= 0}>{store.billsDue > 0 ? rupees(store.billsDue) : 'All paid'}</span></div>
			<div><span class="lbl">Owed now</span><span class="num mid">{rupees(owedAll)}</span></div>
			{#if total.limit > 0}
				<div><span class="lbl">Credit used</span><span class="num mid" style="color: {limitTone(total.percent)}">{Math.round(total.percent)}%</span></div>
			{/if}
		</div>
	</header>

	{#if !store.snap}
		<Skeleton rows={4} height={140} />
	{:else if store.cardList.length === 0}
		<p class="empty">No credit cards yet. They appear after a bank fetch that reads a card.</p>
	{/if}

	<div class="grid">
		{#each cards as { c, v, parts, pool, others, cc }, ci (c.last4)}
			{@const network = M.cardNetwork({ accountType: 'credit', last4: c.last4 }, store.cardOverviews)}
			<article class="card bill stagger-in" style="--i: {ci}">
				<!-- the card, what it owes now, its state -->
				<div class="head">
					<span class="logo"><BankMark bank={c.bank} size={18} /></span>
					<span class="name">
						<b>{c.bank} ••{c.last4}</b>
						<span class="cardname">{M.prettyCardName(c.name) || 'Credit card'} <NetworkMark {network} size={11} /></span>
					</span>
					<span class="right">
						<span class="num owed" style="color: {v.owed.tone === 'pending' ? 'var(--fg)' : tone(v.owed.tone)}" title="Owed now">{v.owed.text}</span>
						{#key v.pill}<span class="pill" in:popIn={{ duration: 280 }} style="--t: {tone(v.pillTone)}">{v.pill.toLowerCase()}</span>{/key}
					</span>
				</div>
				{#if v.gap?.show}<div class="gapline"><CardGap gap={v.gap} /></div>{/if}
				<!-- what to do: the bill to pay, or the latest payment -->
				<div class="todo" class:debit={v.rightUrgent}>
					<span class="line"><Money text={line(v)} /></span>
					{#if canMarkPaid(c, store.bills[c.last4])}
						<button class="btn primary" use:press onclick={() => store.setBillPaid(c.last4, !store.bills[c.last4]?.markedPaid)}>
							{store.bills[c.last4]?.markedPaid ? 'Mark unpaid' : 'Mark paid'}
						</button>
					{/if}
				</div>
				<!-- the card's own limit -->
				{#if pool}
					<div class="limit">
						<div class="bar"><span style="width: max(2px, {Math.min(100, pool.percent)}%); background: {pool.credit > 0 ? 'var(--credit)' : limitTone(pool.percent)}"></span></div>
						<span class="lim-text">
							{#if pool.credit > 0}<span class="credit">+{rupees(pool.credit)} in the card</span>
							{:else}<b style="color: {limitTone(pool.percent)}">{Math.round(pool.percent)}%</b> of <span class="num">{rupees(pool.limit)}</span>{/if}
							{#if others.length}<span class="dim"> · shared with {others.join(', ')}</span>{/if}
						</span>
					</div>
				{/if}
				<!-- the next bill, and every other figure on demand -->
				<button class="foot" aria-expanded={!!open[c.last4]} onclick={() => (open = { ...open, [c.last4]: !open[c.last4] })}>
					<span>{cc.known ? 'Next bill ' + M.formatShortDate(cc.closesOn) : ''}{parts.payNow > 0 && c.dueDate ? ' · pay by ' + M.formatShortDate(c.dueDate) : ''}</span>
					<span class="more">Details <svg viewBox="0 0 24 24" aria-hidden="true" class:up={open[c.last4]}><path d="M6 9l6 6 6-6" /></svg></span>
				</button>
				{#if open[c.last4]}
					<dl transition:slide={{ duration: 200 }}>
						{#each billDetails(c, store.creditPools) as r (r.k)}
							<dt>{r.k}</dt>
							<dd><Money text={r.v} /></dd>
						{/each}
					</dl>
				{/if}
			</article>
		{/each}
	</div>
	<div class="rec-wrap"><RecurringList /></div>
</main>

<style>
	.page {
		width: min(100%, 560px);
		margin: 0 auto;
		padding: 12px 16px 48px;
		display: grid;
		gap: 16px;
	}
	.page.wide {
		width: 100%;
		max-width: var(--page-max);
		padding: 24px 28px 48px;
	}
	.top {
		display: grid;
		gap: 12px;
	}
	h1 {
		margin: 0;
		font-size: var(--t-xl);
	}
	/* the three totals in one row, readable at 360 px */
	.figs {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
	}
	.figs > div {
		display: grid;
		gap: 2px;
		min-width: 0;
	}
	.lbl {
		font-size: 12px;
		font-weight: 600;
		color: var(--dim-2);
	}
	.big {
		font-size: 22px;
		font-weight: 600;
	}
	.mid {
		font-size: 18px;
		font-weight: 600;
	}
	.debit {
		color: var(--debit);
	}
	.credit {
		color: var(--credit);
	}
	.empty {
		color: var(--dim-2);
	}
	.grid {
		display: grid;
		gap: 12px;
		align-items: start;
	}
	.page.wide .grid {
		grid-template-columns: repeat(2, minmax(0, 1fr));
	}
	.bill {
		display: grid;
		gap: 12px;
		padding: 16px 16px 4px;
	}
	.head {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.logo {
		width: 40px;
		height: 40px;
		border-radius: 12px;
		background: var(--raised);
		display: grid;
		place-items: center;
		flex: none;
	}
	.name {
		flex: 1;
		display: grid;
		min-width: 0;
		font-size: 15px;
	}
	.cardname {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 12px;
		color: var(--dim-2);
		white-space: nowrap;
		overflow: hidden;
	}
	.right {
		display: grid;
		justify-items: end;
		gap: 4px;
		flex: none;
	}
	.owed {
		font-size: 20px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}
	/* status: quiet text with a dot in the status colour */
	.gapline {
		margin: 4px 0 0;
	}
	.pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		font-weight: 500;
		color: var(--dim-2);
		white-space: nowrap;
	}
	.pill::before {
		content: '';
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--t, var(--dim-3));
	}
	/* what to do now, with its button when there is one */
	.todo {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		font-size: 13px;
		color: var(--dim-1);
	}
	.todo.debit .line {
		color: var(--debit);
		font-weight: 600;
	}
	.btn {
		flex: none;
		min-height: 44px;
		padding: 0 16px;
		border-radius: 16px;
		font-weight: 600;
		background: var(--chip);
	}
	.btn.primary {
		color: var(--accent-text);
		background: var(--accent-container);
	}
	.limit {
		display: grid;
		gap: 4px;
	}
	.bar {
		height: 6px;
		border-radius: 4px;
		background: var(--track);
		overflow: hidden;
	}
	.bar span {
		display: block;
		height: 100%;
		border-radius: 4px;
	}
	.lim-text {
		font-size: 12px;
		color: var(--dim-2);
	}
	.dim {
		color: var(--dim-3);
	}
	.num {
		font-variant-numeric: tabular-nums;
	}
	/* the next bill and the Details switch: one 44 px row */
	.foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		min-height: 44px;
		border-top: 1px solid var(--sep);
		font-size: 12px;
		color: var(--dim-2);
		text-align: left;
	}
	.more {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		color: var(--accent-text);
		font-weight: 600;
	}
	.more svg {
		width: 16px;
		height: 16px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		transition: transform 160ms var(--ease-out);
	}
	.more svg.up {
		transform: rotate(180deg);
	}
	dl {
		margin: 0 0 12px;
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 8px 16px;
		font-size: 13px;
	}
	dt {
		color: var(--dim-2);
	}
	dd {
		margin: 0;
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
	.rec-wrap {
		margin-top: 8px;
	}
</style>
