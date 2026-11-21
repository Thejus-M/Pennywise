<script lang="ts">
	// The bill slip: a torn top edge, every item (names wrap), then the bill's own lines (discount, charges, GST, round off)
	// and the total. Lines penniwise worked out so the bill adds up carry a
	// small mark. When the lines still do not add up, the gap shows, with a
	// button that fills it in (txdb receipt-balance).
	import { M, store } from '#lib/store.svelte.ts';
	import { slipLines } from './bill-lines.ts';

	let { receipt }: { receipt: any } = $props();
	const items = $derived(receipt.items ?? []);
	const s = $derived(slipLines(receipt));
	const r = (n: number | null | undefined) => (n == null ? '' : (n < 0 ? '-' : '') + '₹' + M.formatGrouped(Math.abs(Number(n))));
	function balance() {
		store.write(['receipt-balance', receipt.id]);
		store.toast('Filling in what the bill is missing…');
	}
</script>

<div class="slip">
	<div class="head">
		<b class="shop">{receipt.merchant || 'Bill'}</b>
		<span class="meta">
			{[receipt.date ? M.formatDate(receipt.date) : '', receipt.time ? M.formatClock(receipt.time) : '', receipt.platform || '', receipt.invoiceNo ? 'Bill ' + receipt.invoiceNo : '']
				.filter(Boolean)
				.join(' · ')}
		</span>
	</div>
	<div class="rule"></div>
	<div class="rows">
		{#each items as it, i (i)}
			<span class="d">
				{it.description || it.name || 'Item'}
				{#if (it.qty && it.qty !== 1) || (it.rate && it.qty && Math.abs(it.rate * it.qty - (it.amount ?? 0)) < 0.01 && it.qty !== 1)}
					<small>{it.qty} × {r(it.rate ?? (it.amount ?? 0) / it.qty)}</small>
				{/if}
			</span>
			<span class="a">{r(it.amount)}</span>
		{/each}
	</div>
	{#if s.lines.length}
		<div class="rule thin"></div>
		<div class="rows extra">
			{#each s.lines as l, i (i)}
				<span class="d" class:sub={l.kind === 'sub'}>
					{l.label}{#if l.workedOut}<span class="wo" title="Worked out by penniwise so the bill adds up">worked out</span>{/if}
				</span>
				<span class="a" class:off={!!l.note}>{l.note === 'free' ? 'free' : r(l.amount)}{#if l.note && l.note !== 'free'}<small> {l.note}</small>{/if}</span>
			{/each}
		</div>
	{/if}
	<div class="rule"></div>
	<div class="rows total"><span class="d">Total</span><span class="a">{r(s.printed ?? receipt.total)}</span></div>
	{#if receipt.paymentMethod || receipt.saved}
		<p class="foot">
			{#if receipt.paymentMethod}Paid by {receipt.paymentMethod}{/if}{#if receipt.paymentMethod && receipt.saved} · {/if}{#if receipt.saved}You saved <span class="num">{r(receipt.saved)}</span>{/if}
		</p>
	{/if}
	{#if s.taxDoubtful}
		<p class="doubt">These tax lines look wrong as read. Check them against the bill.</p>
	{/if}
	{#if !s.ok && s.gap != null}
		<div class="gap">
			<span>{s.empty ? 'No items on this bill yet' : s.gap > 0 ? `${r(s.gap)} is not on the bill lines` : `The lines add up to ${r(-s.gap)} more than was paid`}</span>
			<button type="button" class="fix" onclick={(e) => { e.preventDefault(); e.stopPropagation(); balance(); }}>Make it add up</button>
		</div>
	{/if}
</div>

<style>
	/* A paper bill: torn top edge, the shop centred, items whose names wrap
	   (never cut off), figures in one right-hand column, a dashed rule and
	   the total. It never grows wider than its container. */
	.slip {
		position: relative;
		min-width: 0;
		max-width: 100%;
		padding: 16px 14px 12px;
		border-radius: 0 0 12px 12px;
		background: var(--raised);
		font-size: 13px;
		display: grid;
		gap: 8px;
		overflow-wrap: anywhere;
	}
	.slip::before {
		content: '';
		position: absolute;
		left: 0;
		right: 0;
		top: -5px;
		height: 10px;
		background: radial-gradient(circle at 5px 0, transparent 4px, var(--raised) 4.5px) 0 0 / 10px 10px repeat-x;
	}
	.head {
		display: grid;
		justify-items: center;
		gap: 2px;
		text-align: center;
	}
	.shop {
		font-size: 14px;
		font-weight: 700;
		line-height: 1.3;
	}
	.meta {
		font-size: 12px;
		color: var(--dim-2);
	}
	.rows {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		column-gap: 12px;
		row-gap: 6px;
		align-items: baseline;
	}
	.d {
		min-width: 0;
		line-height: 1.35;
	}
	.d small {
		display: block;
		font-family: var(--mono);
		font-size: 11px;
		color: var(--dim-3);
	}
	.a {
		font-family: var(--mono);
		font-variant-numeric: tabular-nums;
		text-align: right;
		white-space: nowrap;
	}
	.a small {
		font-family: var(--sans);
		font-size: 11px;
		color: var(--dim-3);
	}
	.extra {
		color: var(--dim-1);
		font-size: 12px;
	}
	.d.sub {
		color: var(--dim-2);
	}
	.a.off {
		color: var(--dim-3);
	}
	.wo {
		display: inline-block;
		margin-left: 6px;
		padding: 0 6px;
		border-radius: 6px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-size: 10px;
		font-weight: 700;
		vertical-align: 1px;
	}
	.rule {
		border-top: 1px dashed rgb(var(--fg-rgb) / 0.3);
	}
	.rule.thin {
		border-top-style: dotted;
		opacity: 0.6;
	}
	.total {
		font-size: 15px;
		font-weight: 700;
	}
	.foot {
		margin: 0;
		text-align: center;
		font-size: 12px;
		color: var(--dim-2);
	}
	.doubt {
		margin: 0;
		font-size: 12px;
		color: var(--pending);
	}
	.gap {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		padding: 6px 8px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--pending) 14%, transparent);
		font-size: 12px;
	}
	.fix {
		min-height: 40px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-weight: 700;
		border: 0;
	}
</style>
