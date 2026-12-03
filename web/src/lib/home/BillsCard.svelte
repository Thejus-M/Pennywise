<script lang="ts">
	import CardGap from '#lib/ui/CardGap.svelte';
	// Every card bill in one table: due date, bill, this cycle so far, state.
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { tidy, billView } from '#lib/bills.ts';
	import BankMark from '#lib/ui/BankMark.svelte';

	const r = (n: number) => '₹' + M.formatGrouped(Math.round(n));
	const tone = (t: string) => (t === 'debit' ? 'var(--debit)' : t === 'credit' ? 'var(--credit)' : t === 'pending' ? 'var(--pending)' : 'var(--fg)');
	const total = $derived(store.creditTotal);
	const limitTone = (p: number) => (p >= 50 ? 'var(--debit)' : p >= 30 ? 'var(--pending)' : 'var(--credit)');
	const days = (iso: string) => (iso ? M.daysUntil(iso) : null);
	const owed = $derived(store.cardList.reduce((s: number, c: any) => s + Math.max(0, M.billParts(c).owedNow || 0), 0));
</script>

<section class="card" aria-labelledby="bills-title">
	<h2 class="card-title" id="bills-title">
		<span>Bills <span class="sub">· <span class="num">{r(store.billsDue)}</span> to pay · <span class="num">{r(owed)}</span> owed</span></span>
		<a class="hit" href="/bills">Details</a>
	</h2>
	<table class="tbl">
		<thead>
			<tr><th>Card</th><th>Due / next</th><th class="r" title="What the card owes right now">Owed now</th><th class="r" title="The bill still to pay">To pay</th><th class="r">State</th></tr>
		</thead>
		<tbody>
			{#each store.cardList as c (c.last4)}
				{@const v = billView(c, M.isBillPaid(c, store.bills[c.last4]), store.today)}
				{@const d = days(c.dueDate)}
				{@const cc = M.cycleClose(c)}
				<tr class="click" onclick={() => goto('/bills')} title={tidy(v.line2)}>
					<td><span class="card-cell"><BankMark bank={c.bank} size={12} />{c.bank} <span class="sub">••{c.last4}</span></span></td>
					<!-- a bill to pay: its due day; else when the next bill comes -->
					<td class:debit={d !== null && d <= 3 && v.pillTone === 'debit'}>{#if M.billParts(c).payNow > 0 && c.dueDate}{M.formatDate(c.dueDate)}{#if d !== null && d >= 0}<span class="sub gap">· {d}d</span>{/if}{:else if cc.known}<span class="sub">next bill {M.formatDate(cc.closesOn)}</span>{:else}–{/if}</td>
					<td class="r num" style="color: {v.owed.tone === 'pending' ? 'var(--fg)' : tone(v.owed.tone)}"><CardGap gap={v.gap} compact />{v.owed.text}</td>
					<td class="r num" style="color: {M.billParts(c).payNow > 0 ? tone(v.bill.tone) : 'var(--dim-3)'}">{M.billParts(c).payNow > 0 ? v.bill.text : '–'}</td>
					<td class="r"><span class="pill" style="--t: {tone(v.pillTone)}">{v.pill.toLowerCase()}</span></td>
				</tr>
			{/each}
		</tbody>
	</table>
	{#if total.limit > 0}
		<div class="limit">
			<span>Credit used <span class="num">{r(total.used)}</span> of <span class="num">{r(total.limit)}</span></span>
			<span class="bar-cell"><span style="width: max(2px, {Math.min(100, total.percent)}%); background: {limitTone(total.percent)}"></span></span>
			<b style="color: {limitTone(total.percent)}">{Math.round(total.percent)}%</b>
		</div>
	{/if}
</section>

<style>
	.card-cell {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}
	/* status: quiet text with a dot in the status colour */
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
	.limit {
		display: grid;
		grid-template-columns: auto 1fr auto;
		align-items: center;
		gap: 12px;
		margin-top: 12px;
		font-size: 12px;
		color: var(--dim-2);
	}
	.sub {
		color: var(--dim-2);
		font-weight: 500;
	}
	.gap {
		margin-left: 4px;
	}
</style>
