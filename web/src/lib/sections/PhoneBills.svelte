<script lang="ts">
	import CardGap from '#lib/ui/CardGap.svelte';
	import Money from '#lib/ui/Money.svelte';
	// Phone: card bills as a short list (the desktop shows a table).
	import { store, M } from '#lib/store.svelte.ts';
	import { tidy, billView } from '#lib/bills.ts';
	import BankMark from '#lib/ui/BankMark.svelte';

	const r = (n: number) => '₹' + M.formatGrouped(Math.round(n));
	// what every card owes now, together (a card holding money adds nothing)
	const owed = $derived(store.cardList.reduce((s: number, c: any) => s + Math.max(0, M.billParts(c).owedNow || 0), 0));
	const tone = (t: string) => (t === 'debit' ? 'var(--debit)' : t === 'credit' ? 'var(--credit)' : t === 'pending' ? 'var(--pending)' : 'var(--fg)');
</script>

{#if store.cardList.length > 0}
	<section class="card" aria-labelledby="pb-title">
		<h2 class="card-title" id="pb-title">
			<span>Bills · <span class="num" class:debit={store.billsDue > 0}>{r(store.billsDue)}</span> to pay · <span class="num">{r(owed)}</span> owed</span>
			<a class="hit" href="/bills">Details</a>
		</h2>
		<ul>
			{#each store.cardList as c (c.last4)}
				{@const v = billView(c, M.isBillPaid(c, store.bills[c.last4]), store.today)}
				<li>
					<a href="/bills">
						<span class="logo"><BankMark bank={c.bank} size={14} /></span>
						<span class="info"><b>{c.bank} ••{c.last4}</b>{#if v.gap?.show}<span class="sub"><CardGap gap={v.gap} /></span>{/if}<span class="sub">{#each tidy(v.line2).split(' · ').filter((x) => !x.startsWith('next bill')) as part, i (i)}{#if i > 0}{' · '}{/if}<span class="seg"><Money text={part} /></span>{/each}</span></span>
						<span class="right">
							<!-- what the card owes now; line 2 says what to do about it -->
							<span class="num amt" style="color: {v.owed.tone === 'pending' ? 'var(--fg)' : tone(v.owed.tone)}" title="Owed now">{v.owed.text}</span>
							<span class="pill" style="--t: {tone(v.pillTone)}">{v.pill.toLowerCase()}</span>
						</span>
					</a>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<style>
	.card {
		padding: 16px 20px;
		border-radius: var(--radius-card);
	}
	.card-title {
		font-size: 15px;
		color: var(--fg);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
	}
	li a {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 56px;
		text-decoration: none;
		color: inherit;
		border-top: 1px solid var(--sep);
	}
	li:first-child a {
		border-top: 0;
	}
	.logo {
		width: 36px;
		height: 36px;
		border-radius: 12px;
		background: var(--raised);
		display: grid;
		place-items: center;
		flex: none;
	}
	.info {
		flex: 1;
		min-width: 0;
		display: grid;
		font-size: 14px;
	}
	/* the whole line, wrapped: the payment and the next bill date are never cut */
	.sub {
		font-size: 12px;
		line-height: 1.4;
		color: var(--dim-2);
	}
	/* a part (a payment, a date) never breaks inside; the line wraps between parts */
	.seg {
		white-space: nowrap;
	}
	.right {
		display: grid;
		justify-items: end;
		gap: 2px;
	}
	.amt {
		font-weight: 600;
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
</style>
