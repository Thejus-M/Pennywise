<script lang="ts">
	// Every bank account and card in one table, with when it was fetched
	// and a fetch button per bank.
	import { store, M } from '#lib/store.svelte.ts';
	import { ago, freshnessText } from '#lib/insights.ts';
	import { press } from '#lib/motion.ts';
	import BankMark from '#lib/ui/BankMark.svelte';

	const r = (n: number) => '₹' + M.formatGrouped(Math.round(n));
	const shown = $derived(store.banks.filter((b: any) => b.configured));
	const rowsOf = (b: any) => [
		...store.balances
			.filter((x: any) => x.bank === b.txdb && x.accountType !== 'credit')
			.map((x: any) => ({ id: x.accountId, kind: 'Savings', last4: x.last4, value: r(x.balance), tone: '' })),
		...store.cardList
			.filter((c: any) => c.bank === b.txdb)
			.map((c: any) => {
				const p = M.billParts(c);
				return {
					id: c.accountId,
					kind: 'Card',
					last4: c.last4,
					value: p.inCredit ? r(Math.abs(p.payNow)) : p.payNow > 0 ? r(p.payNow) : 'no dues',
					tone: p.inCredit ? 'credit' : p.payNow > 0 ? 'debit' : ''
				};
			})
	];
	const total = $derived(store.balances.filter((x: any) => x.accountType !== 'credit').reduce((s: number, x: any) => s + (x.balance || 0), 0));
</script>

<section class="card" aria-labelledby="acc-title">
	<h2 class="card-title" id="acc-title">
		<span>Accounts <span class="sub">· <span class="num">{r(total)}</span> cash</span></span>
		<a href="/accounts">Manage</a>
	</h2>
	{#if shown.length === 0}
		<p class="empty">No bank set up yet. <a href="/settings">Add one in Settings</a>.</p>
	{:else}
		<table class="tbl">
			<thead><tr><th>Bank</th><th>Account</th><th class="r">Balance or due</th><th class="r"><span class="wide-only">Fetched</span></th><th></th></tr></thead>
			<tbody>
				{#each shown as b (b.id)}
					{@const f = store.freshOf(b)}
					{@const rows = rowsOf(b)}
					{#each rows.length ? rows : [{ id: b.id, kind: '–', last4: '', value: '–', tone: '' }] as a, i (a.id)}
						<tr>
							<td>{#if i === 0}<span class="bank"><BankMark bank={b.txdb} size={12} />{b.label}</span>{/if}</td>
							<td class="sub">{a.kind}{a.last4 ? ' ••' + a.last4 : ''}</td>
							<td class="r" class:debit={a.tone === 'debit'} class:credit={a.tone === 'credit'}>
								{#if a.value.startsWith('₹')}<span class="num">{a.value}</span>{#if a.kind === 'Card'}<span class="sub gap">{a.tone === 'credit' ? 'credit' : 'due'}</span>{/if}{:else}{a.value}{/if}
							</td>
							<td class="r sub">{#if i === 0}<span class="dot {f}" title={freshnessText[f]} aria-label={freshnessText[f]}></span><span class="wide-only">{store.running === b.id ? 'now' : ago(store.lastFetched[b.txdb])}</span>{/if}</td>
							<td class="r">
								{#if i === 0}
									<button
										class="go hit"
										class:spin={store.running === b.id}
										disabled={!!store.running || !b.installed}
										aria-label="Fetch {b.label}"
										title="Fetch {b.label}"
										use:press
										onclick={() => store.startFetch(b.id)}
									>
										<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5" /></svg>
									</button>
								{/if}
							</td>
						</tr>
					{/each}
				{/each}
			</tbody>
		</table>
	{/if}
</section>

<style>
	.bank {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-weight: 650;
	}
	.sub {
		color: var(--dim-2);
		font-weight: 500;
	}
	.gap {
		margin-left: 4px;
	}
	.dot {
		display: inline-block;
		width: 7px;
		height: 7px;
		margin-right: 6px;
		border-radius: 50%;
		background: var(--credit);
		vertical-align: 1px;
	}
	.dot.stale,
	.dot.never {
		background: var(--dim-4);
	}
	.dot.failed,
	.dot.mismatch {
		background: var(--debit);
	}
	.go {
		width: 26px;
		height: 26px;
		border-radius: 8px;
		display: inline-grid;
		place-items: center;
		color: var(--dim-1);
		vertical-align: middle;
	}
	.go:hover:not(:disabled) {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.go:disabled:not(.spin) {
		opacity: 0.35;
	}
	.go svg {
		width: 15px;
		height: 15px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	/* Anticipation: a short wind-back before the spin. */
	.spin svg {
		animation:
			windup 160ms var(--ease-in) both,
			spin 900ms linear 160ms infinite;
	}
	@keyframes windup {
		to {
			transform: rotate(-25deg);
		}
	}
	@keyframes spin {
		from {
			transform: rotate(-25deg);
		}
		to {
			transform: rotate(335deg);
		}
	}
	@media (max-width: 899px) {
		.wide-only {
			display: none;
		}
		.go {
			width: 40px;
			height: 40px;
		}
	}
	.empty a {
		color: var(--accent-text);
	}
</style>
