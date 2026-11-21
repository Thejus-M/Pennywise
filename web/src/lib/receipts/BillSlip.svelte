<script lang="ts">
	// The widget's bill slip: a torn top edge, every item with dotted
	// leaders, then the bill's own lines (discount, charges, GST, round off)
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
		<b>{receipt.merchant || 'Bill'}</b>
		<span>{receipt.date ? M.formatDate(receipt.date) : ''}{receipt.time ? ' · ' + M.formatClock(receipt.time) : ''}</span>
	</div>
	{#each items as it, i (i)}
		<div class="line">
			<span class="d">{it.description || it.name || 'Item'}{it.qty && it.qty !== 1 ? ' × ' + it.qty : ''}</span>
			<span class="dots"></span>
			<span class="a">{r(it.amount)}</span>
		</div>
	{/each}
	{#if s.lines.length}
		<div class="rule thin"></div>
		{#each s.lines as l, i (i)}
			<div class="line" class:sub={l.kind === 'sub'} class:off={!!l.note}>
				<span class="d">{l.label}{#if l.workedOut}<span class="wo" title="Worked out by penniwise so the bill adds up"> · worked out</span>{/if}</span>
				<span class="dots"></span>
				<span class="a">{l.note === 'free' ? 'free' : r(l.amount)}{l.note && l.note !== 'free' ? ` (${l.note})` : ''}</span>
			</div>
		{/each}
	{/if}
	<div class="rule"></div>
	<div class="line total"><span class="d">TOTAL</span><span class="dots"></span><span class="a">{r(s.printed ?? receipt.total)}</span></div>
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
	.slip {
		position: relative;
		padding: 14px 12px 10px;
		border-radius: 0 0 10px 10px;
		background: var(--raised);
		font-family: var(--mono);
		font-size: 12px;
		display: grid;
		gap: 3px;
	}
	/* Torn top edge. */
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
		display: flex;
		justify-content: space-between;
		gap: 8px;
		font-family: var(--sans);
		font-size: 13px;
		margin-bottom: 4px;
	}
	.head span {
		color: var(--dim-2);
		font-size: 12px;
	}
	.line {
		display: flex;
		align-items: baseline;
		gap: 6px;
	}
	.d {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		max-width: 70%;
	}
	.dots {
		flex: 1;
		border-bottom: 1px dotted rgb(var(--fg-rgb) / 0.25);
		transform: translateY(-3px);
	}
	.a {
		white-space: nowrap;
	}
	.line.sub {
		color: var(--dim-2);
	}
	.line.off .a {
		color: var(--dim-3);
	}
	.wo {
		color: var(--accent-text);
		font-family: var(--sans);
		font-size: 11px;
	}
	.rule.thin {
		border-top-style: dotted;
		opacity: 0.6;
	}
	.doubt {
		margin: 6px 0 0;
		font-family: var(--sans);
		font-size: 12px;
		color: var(--pending);
	}
	.gap {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 6px;
		margin-top: 6px;
		padding: 6px 8px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--pending) 14%, transparent);
		font-family: var(--sans);
	}
	.fix {
		min-height: 32px;
		padding: 0 10px;
		border-radius: 8px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-weight: 700;
		border: 0;
	}
	.rule {
		margin: 4px 0 2px;
		border-top: 1px dashed rgb(var(--fg-rgb) / 0.3);
	}
	.total {
		font-weight: 700;
	}
</style>
