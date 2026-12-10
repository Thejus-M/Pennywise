<script lang="ts">
	import ItemPhoto from './ItemPhoto.svelte';
	import { productItems } from './photo.ts';
	import OriginalBill from './OriginalBill.svelte';
	// The bill slip: a torn top edge, every item (names wrap), then the bill's own lines (discount, charges, GST, round off)
	// and the total. Lines pennywise worked out so the bill adds up carry a
	// small mark. When the lines still do not add up, the gap shows, with a
	// button that fills it in (txdb receipt-balance).
	import { M, store } from '#lib/store.svelte.ts';
	import { slipLines } from './bill-lines.ts';
	import { countUp, firstTime } from '#lib/motion.ts';
	import { untrack } from 'svelte';
	import { lineShares, personInitials, splitColor } from '#lib/split/maths.ts';
	import { shareModel } from '#lib/split/share.ts';
	import SplitStub from '#lib/split/SplitStub.svelte';

	// readonly: the slip only shows the bill (the row panel). Edits happen in the view-bill page.
	// split (the bill view): who had each item, printed under it, and who owes what under the total.
	// `sid` is what the split is saved against (the payment, or the bill until it is linked).
	// full (the bill view only): a long bill folds after FOLD items, and the tax and charge lines sit under the total as info.
	let { receipt, readonly = false, split = null, sid = '', day = '', noOriginal = false, full = false }: { receipt: any; readonly?: boolean; split?: any; sid?: string; day?: string; noOriginal?: boolean; full?: boolean } = $props();
	const order = $derived<string[]>(['You', ...((split?.detail?.people as string[]) ?? (split?.people ?? []).map((p: any) => p.person))]);
	// A person picked (an avatar on a line or in the list): their lines light up with their part.
	let focus = $state<string | null>(null);
	const pick = (n: string) => (focus = focus === n ? null : n);
	const sm = $derived(split ? shareModel(receipt.merchant || 'Bill', '', split, receipt) : null);
	const whoOf = (it: any) => (split?.detail && Number(it.amount) > 0 ? lineShares(split.detail, it.line, Number(it.amount)) : []);
	const items = $derived(receipt.items ?? []);
	const itemsSaved = $derived(M.itemsSaved(items));
	// one item: the bill reads like an online order, not a printed slip
	const products = $derived(productItems(receipt));
	const orderLook = $derived(products.length === 1 && !!products[0].photo);
	// the slip rows: every line, less the product the order card shows
	const rowItems = $derived(orderLook ? items.filter((i: any) => i !== products[0]) : items);
	const FOLD = 8;
	let unfolded = $state(false);
	const folds = $derived(full && rowItems.length > FOLD + 1);
	const shownItems = $derived(folds && !unfolded ? rowItems.slice(0, FOLD) : rowItems);
	// an item's own category, only when it differs from the bill's
	const billCat = $derived(receipt.category?.category ?? '');
	const ownCat = (it: any): string => (it.category?.category && it.category.category !== billCat ? it.category.category : '');
	const s = $derived(slipLines(receipt));
	// Hero: the first time a bill is opened in this visit, it prints out:
	// the paper unrolls from the torn edge, the lines tick in one by one
	// (capped), the rules draw, the total counts up, the worked-out tags pop.
	const print = firstTime('slip:' + untrack(() => receipt.id));
	const totalValue = $derived(Number(s.printed ?? receipt.total) || 0);
	const lastStep = $derived(Math.min(shownItems.length, 10) + (full ? 0 : Math.min(s.lines.length, 6)));
	const r = (n: number | null | undefined) => (n == null ? '' : (n < 0 ? '-' : '') + '₹' + M.formatGrouped(Math.abs(Number(n))));
	/** 2, 0.486, 1.098: whole counts plain, weights to three places at most. */
	const qtyText = (q: number) => (Number.isInteger(q) ? String(q) : String(Math.round(q * 1000) / 1000));
	function balance() {
		store.write(['receipt-balance', receipt.id]);
		store.toast('Filling in what the bill is missing…');
	}
</script>

<div class="slip" class:print style="--n: {lastStep}">
	<div class="head">
		<b class="shop">{receipt.merchant || 'Bill'}</b>
		<span class="meta">
			{[receipt.date ? M.formatDate(receipt.date) : '', receipt.time ? M.formatClock(receipt.time) : '', receipt.platform || '', receipt.invoiceNo ? 'Bill ' + receipt.invoiceNo : '']
				.filter(Boolean)
				.join(' · ')}
		</span>
	</div>
	<div class="rule"></div>
	{#if orderLook}
		{@const it = products[0]}
		{@const disc = M.itemDiscount(it)}
		{@const q = Number(it.qty)}
		<!-- one item: an online-order card (the product, its price, the order facts) in place of the slip rows -->
		<div class="order">
			<span class="op" class:empty={!it.photo}>{#if it.photo}<ItemPhoto receiptId={receipt.id} line={it.line} alt={it.description} zoom />{:else}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7l9-4 9 4-9 4-9-4zM3 7v10l9 4 9-4V7M12 11v10" /></svg>{/if}</span>
			<span class="oi">
				<b class="on">{it.description || it.name || 'Item'}</b>
				{#if q && q !== 1}<span class="oq">Qty {qtyText(q)}{#if it.rate != null} · {r(it.rate)} each{/if}</span>{/if}
				<span class="opr">{disc?.free ? 'Free' : r(it.amount)}{#if disc}<s>{r(disc.original)}</s>{/if}</span>
				<span class="ochips">
					{#if receipt.platform}<span class="oc">{receipt.platform}</span>{/if}
					{#if receipt.date}<span class="oc">Ordered {M.formatDate(receipt.date)}</span>{/if}
					{#if receipt.deliveryDate}<span class="oc">Delivered {M.formatDate(receipt.deliveryDate)}</span>{/if}
					{#if receipt.orderId}<span class="oc">#{receipt.orderId}</span>{/if}
					<span class="oc" class:paid={receipt.state === 'linked'}>{receipt.state === 'linked' ? 'Paid' : 'Not linked'}</span>
				</span>
			</span>
		</div>
	{/if}
	<div class="items">
		{#each shownItems as it, i (i)}
			{@const q = Number(it.qty)}
			{@const rate = it.rate != null ? Number(it.rate) : q ? (Number(it.amount) || 0) / q : null}
			{@const disc = M.itemDiscount(it)}
			{@const who = whoOf(it)}
			{@const mine = focus ? who.find((x: any) => x.name === focus) : null}
			{@const cat = ownCat(it)}
			<!-- line 1: name (and its own category) left, the amount right; line 2, under the name: quantity × price,
			     MRP, my part and who had it. The amount stays on the name's line at every width. -->
			{@const sub = (q && q !== 1 && rate != null) || disc || mine || who.length}
			<div class="it" class:dim={focus && !mine} style="--i: {Math.min(i, 10)}">
				<span class="name">{#if it.photo && receipt.id}<ItemPhoto receiptId={receipt.id} line={it.line} alt={it.description} zoom />{/if}{it.description || it.name || 'Item'}{#if cat}<span class="icat" title="This item's category">{cat}</span>{/if}</span>
				<span class="a" class:off={disc?.free}>{disc?.free ? 'free' : r(it.amount)}</span>
				{#if sub}
					<span class="end">
						{#if q && q !== 1 && rate != null}<span class="qty">{qtyText(q)} × {r(rate)}</span>{/if}
						{#if disc}<span class="qty">MRP <s>{r(disc.original)}</s> <span class="saved">{disc.free ? 'free' : '−' + r(disc.saved)}</span></span>{/if}
						{#if mine}<span class="part">{focus === 'You' ? 'yours' : focus?.split(' ')[0]} {r(mine.amount)}</span>{/if}
						{#if who.length}
							<span class="avs" title={who.map((x: any) => `${x.name}: ${r(x.amount)}`).join('\n')}>
								{#each who.slice(0, who.length > 4 ? 3 : 4) as x (x.name)}<button type="button" class="pc" class:on={focus === x.name} style="background:{splitColor(x.name, order)}" aria-label="{x.name}: {r(x.amount)}" aria-pressed={focus === x.name} onclick={() => pick(x.name)}>{x.name === 'You' ? 'Y' : personInitials(x.name)}</button>{/each}
								{#if who.length > 4}<span class="pc more">+{who.length - 3}</span>{/if}
							</span>
						{/if}
					</span>
				{/if}
			</div>
		{/each}
		{#if folds}
			<button type="button" class="more-items" aria-expanded={unfolded} onclick={() => (unfolded = !unfolded)}>{unfolded ? 'Show fewer items' : `Show all ${rowItems.length} items`}</button>
		{/if}
	</div>
	{#if s.lines.length && !full}
		<div class="rule thin"></div>
		<div class="rows extra">
			{#each s.lines as l, i (i)}
				<span class="d" class:sub={l.kind === 'sub'} style="--i: {Math.min(items.length, 10) + Math.min(i, 6)}">
					{l.label}{#if l.workedOut}<span class="wo" title="Worked out by pennywise so the bill adds up">worked out</span>{/if}
				</span>
				<span class="a" class:off={!!l.note} style="--i: {Math.min(items.length, 10) + Math.min(i, 6)}">{l.note === 'free' ? 'free' : r(l.amount)}{#if l.note && l.note !== 'free'}<small>{' ' + l.note}</small>{/if}</span>
			{/each}
		</div>
	{/if}
	<div class="rule"></div>
	<div class="rows total">
		<span class="d">Total</span>
		{#if print}<span class="a" use:countUp={{ value: totalValue, format: r }}></span>{:else}<span class="a">{r(s.printed ?? receipt.total)}</span>{/if}
	</div>
	{#if s.lines.length && full}
		<!-- the bill's own lines (subtotal, discount, tax, round off) as info under the total -->
		<ul class="info" aria-label="Bill lines">
			{#each s.lines as l, i (i)}
				<li>{l.label} <span class="num">{l.note === 'free' ? 'free' : r(l.amount)}</span>{#if l.note && l.note !== 'free'}<small>{' ' + l.note}</small>{/if}{#if l.workedOut}<span class="wo" title="Worked out by pennywise so the bill adds up">worked out</span>{/if}</li>
			{/each}
		</ul>
	{/if}
	{#if split}
		<!-- the split, printed under the total: who owes what, and what to do about it -->
		<div class="rule"></div>
		<div class="sp-head">
			<b>Split · {split.people.length + 1}</b>
			<span class="sp-owed" class:ok={!(split.owed > 0.005)}>{split.owed > 0.005 ? r(split.owed) + ' owed' : 'all paid back ✓'}</span>
			{#if sid && !readonly}<a class="sp-edit" href="/split/{sid}">Edit split</a>{/if}
		</div>
		{#if sm && Math.abs(sm.extras) >= 0.01}
			<p class="sp-x">{sm.extras < 0 ? 'Discount' : 'Tax and charges'} {r(sm.extras)} · {sm.sharing.length === 1 ? 'yours' : `split by ${sm.sharing.length}, ${r(sm.extraEach)} each`}</p>
		{/if}
		<SplitStub sid={sid} {split} {day} {order} {focus} onpick={pick} />
		{#if split.onBill}<p class="foot">Saved on this bill. It moves to the payment when you link the bill.</p>{/if}
	{/if}
	{#if receipt.paymentMethod || receipt.saved || itemsSaved > 0}
		<p class="foot">
			{#if receipt.paymentMethod}Paid by {receipt.paymentMethod}{/if}{#if receipt.paymentMethod && receipt.saved} · {/if}{#if receipt.saved}You saved <span class="num">{r(receipt.saved)}</span>{:else if itemsSaved > 0}You saved <span class="num">{r(itemsSaved)}</span> on the items{/if}
		</p>
	{/if}
	{#if s.taxDoubtful}
		<p class="doubt">These tax lines look wrong as read. Check them against the bill.</p>
	{/if}
	{#if !s.ok && s.gap != null}
		<div class="gap">
			<span>{s.empty ? 'No items on this bill yet' : s.gap > 0 ? `${r(s.gap)} is not on the bill lines` : `The lines add up to ${r(-s.gap)} more than was paid`}</span>
			{#if !readonly}<button type="button" class="fix" onclick={(e) => { e.preventDefault(); e.stopPropagation(); balance(); }}>Make it add up</button>{/if}
		</div>
	{/if}
	{#if !noOriginal}<OriginalBill {receipt} />{/if}
</div>

<style>
	.order { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 16px; align-items: start; padding: 8px 0 12px; }
	.op { display: grid; place-items: center; width: 104px; height: 104px; border-radius: 16px; background: #fff; overflow: hidden; }
	.op :global(.ph) { width: 100%; height: 100%; margin: 0; border-radius: 0; }
	.op.empty { background: color-mix(in srgb, var(--fg) 8%, transparent); color: var(--dim-2); }
	.op svg { width: 40px; height: 40px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linejoin: round; }
	.oi { display: grid; gap: 8px; min-width: 0; }
	.on { font-family: var(--sans, inherit); font-size: 15px; line-height: 1.3; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
	.oq { color: var(--dim-2); font-size: 12px; }
	.opr { font-family: var(--mono); font-size: 20px; font-weight: 600; font-variant-numeric: tabular-nums; }
	.opr s { margin-left: 8px; color: var(--dim-3); font-size: 12px; font-weight: 500; }
	.ochips { display: flex; flex-wrap: wrap; gap: 8px; }
	.oc { padding: 2px 8px; border-radius: 999px; background: color-mix(in srgb, var(--fg) 8%, transparent); color: var(--dim-1, var(--fg)); font-size: 11px; line-height: 18px; }
	.oc.paid { background: color-mix(in srgb, var(--credit) 18%, transparent); color: var(--credit); }
	@media (max-width: 420px) { .order { grid-template-columns: 1fr; } .op { width: 100%; height: 180px; } }
	/* A paper bill: torn top edge, the shop centred, items whose names wrap
	   (never cut off), figures in one right-hand column, a dashed rule and
	   the total. It never grows wider than its container. */
	.slip {
		position: relative;
		min-width: 0;
		max-width: 100%;
		padding: 16px 16px 12px;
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
		font-weight: 600;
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
		row-gap: 8px;
		align-items: baseline;
	}
	.d {
		min-width: 0;
		line-height: 1.35;
	}
	.items {
		display: grid;
		gap: 8px;
	}
	.it {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: baseline;
		column-gap: 12px;
		row-gap: 2px;
		line-height: 1.35;
		transition: opacity 0.15s;
	}
	.name {
		min-width: 0;
	}
	.it > .a {
		grid-column: 2;
		grid-row: 1;
		min-width: 6ch;
	}
	.end {
		grid-column: 1 / -1;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 12px;
	}
	.icat {
		display: inline-block;
		margin-left: 8px;
		padding: 0 8px;
		border-radius: 8px;
		background: var(--chip);
		color: var(--dim-1);
		font-size: 11px;
		vertical-align: 1px;
	}
	.more-items {
		justify-self: start;
		min-height: 32px;
		padding: 0 12px;
		border-radius: 8px;
		background: var(--chip);
		color: var(--fg);
		font-size: 12px;
		font-weight: 600;
	}
	.more-items:hover {
		background: var(--chip-hover);
	}
	.info {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		gap: 4px 16px;
		font-size: 12px;
		color: var(--dim-2);
	}
	.info .num {
		font-family: var(--mono);
		color: var(--dim-1);
	}
	/* Quantity x price on the line under the item name: figures in fixed-width
	   digits, so it lines up with the name above it. */
	.qty {
		font-size: 12px;
		font-variant-numeric: tabular-nums;
		letter-spacing: 0;
		color: var(--dim-3);
	}
	.a {
		font-family: var(--mono);
		font-variant-numeric: tabular-nums;
		text-align: right;
		white-space: nowrap;
	}
	.saved {
		color: var(--credit);
		font-weight: 600;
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
		margin-left: 8px;
		padding: 0 8px;
		border-radius: 8px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-size: 10px;
		font-weight: 600;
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
		font-weight: 600;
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
		gap: 8px;
		padding: 8px 8px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--pending) 14%, transparent);
		font-size: 12px;
	}
	.fix {
		min-height: 40px;
		padding: 0 12px;
		border-radius: 8px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-weight: 600;
		border: 0;
	}
	/* ---- the split on the bill ---- */
	.dim {
		opacity: 0.35;
		transition: opacity 0.15s;
	}
	.avs {
		display: inline-flex;
		padding-left: 4px;
		flex: none;
	}
	.pc {
		box-sizing: border-box;
		display: inline-grid;
		place-items: center;
		width: 18px;
		height: 18px;
		margin-left: -4px;
		padding: 0;
		border: 2px solid var(--raised);
		border-radius: 50%;
		color: #111;
		font-size: 8px;
		font-weight: 600;
		line-height: 1;
		cursor: pointer;
		transition: transform 0.12s;
	}
	.pc:hover,
	.pc.on {
		filter: brightness(1.12);
		z-index: 1;
	}
	.pc.more {
		width: auto;
		padding: 0 4px;
		border-radius: 8px;
		background: var(--fill-normal);
		color: var(--dim-1);
		cursor: default;
	}
	.part {
		font-size: 11px;
		color: var(--dim-2);
		font-variant-numeric: tabular-nums;
	}
	.sp-head {
		display: flex;
		align-items: baseline;
		gap: 12px;
	}
	.sp-head b {
		font-size: 12px;
	}
	.sp-owed {
		flex: 1;
		font-size: 12px;
		color: var(--debit);
	}
	.sp-owed.ok {
		color: var(--credit);
	}
	.sp-edit {
		color: var(--accent);
		font-size: 12px;
		font-weight: 600;
	}
	.sp-x {
		margin: -2px 0 0;
		font-size: 11px;
		color: var(--dim-2);
	}
	@media (pointer: coarse) {
		.pc {
			width: 24px;
			height: 24px;
			font-size: 9px;
		}
		.sp-edit {
			display: inline-flex;
			align-items: center;
			min-height: 44px;
		}
	}
	/* ---- the print (hero) ---- */
	@keyframes unroll {
		from {
			clip-path: inset(-10px 0 100% 0 round 0 0 12px 12px);
		}
		to {
			clip-path: inset(-10px 0 0 0 round 0 0 12px 12px);
		}
	}
	@keyframes tick-in {
		from {
			opacity: 0;
			transform: translateY(-5px);
		}
	}
	@keyframes draw-x {
		from {
			transform: scaleX(0);
		}
	}
	@keyframes tag-pop {
		0% {
			opacity: 0;
			transform: scale(0.5);
		}
		60% {
			opacity: 1;
			transform: scale(1.15);
		}
	}
	.print {
		animation: unroll var(--t-hero) var(--ease-out) both;
	}
	.print .head {
		animation: tick-in var(--t-slow) var(--ease-out) 60ms both;
	}
	.print .it,
	.print .rows .d,
	.print .rows .a {
		animation: tick-in 280ms var(--ease-out) both;
		animation-delay: calc(140ms + var(--i, 0) * 34ms);
	}
	.print .rule {
		transform-origin: 0 50%;
		animation: draw-x 420ms var(--ease-out) 120ms both;
	}
	.print .rule + .rows.total .d,
	.print .rule + .rows.total .a {
		animation: tick-in 320ms var(--ease-spring) both;
		animation-delay: calc(180ms + var(--n, 0) * 34ms);
	}
	.print .wo {
		animation: tag-pop 320ms var(--ease-settle) both;
		animation-delay: calc(260ms + var(--n, 0) * 34ms);
	}
	.print .info,
	.print .foot,
	.print .gap,
	.print .doubt {
		animation: tick-in 300ms var(--ease-out) both;
		animation-delay: calc(260ms + var(--n, 0) * 34ms);
	}
</style>
