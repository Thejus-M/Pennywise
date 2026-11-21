<script lang="ts">
	// The widget's bill slip: a torn top edge, items with dotted leaders, a
	// dashed rule and the total.
	import { M } from '#lib/store.svelte.ts';

	let { receipt, max = 0 }: { receipt: any; max?: number } = $props();
	const items = $derived(max > 0 ? (receipt.items ?? []).slice(0, max) : (receipt.items ?? []));
	const more = $derived((receipt.items ?? []).length - items.length);
	const r = (n: number | null | undefined) => (n == null ? '' : '₹' + M.formatGrouped(Math.abs(Number(n))));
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
	{#if more > 0}<div class="more">and {more} more</div>{/if}
	<div class="rule"></div>
	<div class="line total"><span class="d">TOTAL</span><span class="dots"></span><span class="a">{r(receipt.total)}</span></div>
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
	.more {
		color: var(--dim-3);
	}
	.rule {
		margin: 4px 0 2px;
		border-top: 1px dashed rgb(var(--fg-rgb) / 0.3);
	}
	.total {
		font-weight: 700;
	}
</style>
