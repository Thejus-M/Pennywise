<script lang="ts">
	import { api } from '#lib/api.ts';
	// One receipt: the photo (click to zoom), what was read from it, the
	// payment it is linked to, and what to do with it.
	import { store, M } from '#lib/store.svelte.ts';
	import { replay } from '#lib/motion.ts';
	import LinkPicker from './LinkPicker.svelte';
	import BillEditor from './BillEditor.svelte';
	import BillSlip from './BillSlip.svelte';
	import { receiptCommands, receiptNotes, rowsFromItems, slipLines, type BillRow } from './bill-lines';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';
	import Icon from '#lib/ui/Icon.svelte';
	import ReceivedSect from '#lib/sections/ReceivedSect.svelte';
	import SplitSect from '#lib/split/SplitSect.svelte';

	let { receipt, onclose }: { receipt: any; onclose?: () => void } = $props();

	let zoom = $state(false);
	let editing = $state(false);
	let rows = $state<BillRow[]>([]);
	let head = $state({ merchant: '', date: '', total: '' });
	function startEdit() {
		rows = rowsFromItems(receipt.items ?? []);
		if (rows.length === 0) rows = [{ d: '', q: '', p: '' }];
		head = { merchant: receipt.merchant ?? '', date: receipt.date ?? '', total: String(receipt.total ?? '') };
		editing = true;
	}
	function saveEdit() {
		const before = { merchant: receipt.merchant ?? '', date: receipt.date ?? '', total: String(receipt.total ?? '') };
		const cmds = receiptCommands(receipt.id, rowsFromItems(receipt.items ?? []), rows, before, head);
		const items = rows.filter((r) => r.d.trim()).map((r, i) => ({ line: r.line ?? 1000 + i, description: r.d.trim(), qty: r.q === '' ? null : Number(r.q), amount: r.p === '' ? null : Number(r.p) }));
		store.saveReceiptItems(receipt.id, cmds, items, { merchant: head.merchant, date: head.date, total: Number(head.total) || receipt.total });
		editing = false;
	}
	let linking = $state(false);
	let armed = $state(false);
	let armTimer: ReturnType<typeof setTimeout>;
	let removeBtn = $state<HTMLButtonElement>();

	// A clubbed bill (txdb clubs): its own photo, then the other screenshots of the same order.
	const images = $derived([receipt.id, ...(receipt.pages ?? []).map((p: any) => p.id)]);
	let shown = $state(0);
	const imageId = $derived(images[Math.min(shown, images.length - 1)]);
	const txn = $derived(receipt.transactionId ? store.transactions.find((t: any) => t.id === receipt.transactionId) : null);
	const hasPhoto = $derived(!!receipt.storedPath || !!receipt.imageSaved);
	const r2 = (n: number | null | undefined) => (n == null ? '–' : '₹' + M.formatGrouped(Math.abs(Number(n))));
	const stateText: Record<string, string> = { unmatched: 'To link', linked: 'Linked', cash: 'Paid in cash', ignored: 'Not a bill' };
	// A bill with no item lines but a subtotal, fees or tax still gets the
	// slip, which knows when the tax is already in a fee (QA R2-9).
	const slip = $derived(!slipLines(receipt).empty);
	const notes = $derived(receiptNotes(receipt, slip && !editing));
	const title = $derived(receipt.merchant || (txn ? M.transactionDisplayName(txn, store.merchantNames) : '') || 'Receipt');
	// Split with friends: on the linked payment, else on the bill until it is linked (txdb/splits.py).
	const splitId = $derived(M.billSplitTarget(receipt));
	const canSplit = $derived(Number(receipt.total) > 0 && receipt.state !== 'ignored');

	function remove() {
		if (!armed) {
			armed = true;
			replay(removeBtn, 'shake');
			clearTimeout(armTimer);
			armTimer = setTimeout(() => (armed = false), 3500);
			return;
		}
		armed = false;
		store.removeReceipt(receipt.id);
		onclose?.();
	}
	const kindOf = (id: string) => ((receipt.pages ?? []).find((p: any) => p.id === id)?.kind ?? 'page') as 'page' | 'view';
	// Crop each line's product photo again from the bill's screenshot (txdb item-photos <id>)
	let cropping = $state(false);
	async function recrop() {
		if (cropping) return;
		cropping = true;
		try {
			const res = await api.post<{ found: number; skipped?: string }>(`/receipts/${encodeURIComponent(receipt.id)}/item-photos`);
			store.toast(res.skipped ? res.skipped : res.found ? `${res.found} product photo${res.found === 1 ? '' : 's'} found` : 'No product photos on this bill');
			await store.refresh(true);
		} catch (e) {
			store.toast(e instanceof Error ? e.message : 'Could not crop the photos');
		} finally {
			cropping = false;
		}
	}
</script>

<article class="view">
	<header>
		<CatAvatar category={receipt.category?.category} amount={-1} size={40} />
		<div class="ttl">
			<h2>{title}</h2>
			<span class="sub">{receipt.date ? M.formatDate(receipt.date) : 'No date'}{receipt.time ? ' · ' + M.formatClock(receipt.time) : ''}{receipt.platform ? ' · ' + receipt.platform : ''}</span>
		</div>
		<div class="tot">
			<span class="num big">{r2(receipt.total)}</span>
			<span class="state s-{receipt.state}">{stateText[receipt.state] ?? receipt.state}</span>
		</div>
		{#if onclose}<button class="close hit" aria-label="Close" onclick={onclose}><Icon name="close" /></button>{/if}
	</header>

	{#if linking}
		<LinkPicker {receipt} oncancel={() => (linking = false)} onpick={(id) => { store.linkReceipt(receipt.id, id); linking = false; }} />
	{:else}
		<!-- the three things a bill is for, in front; everything else under More (bug #24) -->
		<div class="actions" data-edit>
			{#if receipt.state === 'linked'}
				<button class="btn" onclick={() => store.unlinkReceipt(receipt.id)}>Unlink</button>
			{:else}
				<button class="btn primary" onclick={() => (linking = true)}>Link to a payment</button>
			{/if}
			{#if canSplit}
				<a class="btn split" href="/split/{splitId}" title="Who had which item, and who owes you"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="9" cy="8" r="3" /><circle cx="17" cy="9" r="2.5" /><path d="M3.5 19c.6-3 2.8-5 5.5-5s4.9 2 5.5 5M15 14.2c2.6-.3 4.8 1.4 5.5 4.8" /></svg>{receipt.split ? 'Edit split' : 'Split'}</a>
			{/if}
			{#if receipt.category?.category}
				<span class="cat" title={receipt.category.source === 'user' ? 'Your category' : 'Suggested from the bill and its time'}>{receipt.category.category}{receipt.category.subcategory ? ' › ' + receipt.category.subcategory : ''}{receipt.category.source === 'user' ? '' : ' (suggested)'}</span>
			{/if}
			<span class="spacer"></span>
			<details class="more">
				<summary class="btn">More</summary>
				<div class="menu" role="menu">
					<button class="item" role="menuitem" onclick={startEdit}>Edit bill</button>
					{#if (receipt.items ?? []).length && (receipt.storedPath || receipt.thumbPath || receipt.imageSaved)}<button class="item" role="menuitem" disabled={cropping} onclick={recrop}>{cropping ? 'Cropping…' : 'Re-crop item photos'}</button>{/if}
					<a class="item" role="menuitem" href="/receipts?club={encodeURIComponent(receipt.id)}">Join another bill</a>
					{#if canSplit && !receipt.split && store.cashewTracks}<a class="item" role="menuitem" href="/split/{splitId}?import=1">Import split from Cashew</a>{/if}
					{#if receipt.pages?.length}<button class="item" role="menuitem" onclick={() => store.unclubReceipt(receipt.id)}>Unclub</button>{/if}
					{#if receipt.state !== 'cash'}<button class="item" role="menuitem" onclick={() => store.receiptCash(receipt.id)}>Paid in cash</button>{/if}
					{#if receipt.state !== 'ignored'}<button class="item" role="menuitem" onclick={() => store.receiptIgnore(receipt.id)}>Not a bill</button>{/if}
					<button class="item danger" role="menuitem" bind:this={removeBtn} onclick={remove}>{armed ? 'Click again to remove' : 'Remove'}</button>
				</div>
			</details>
		</div>
	{/if}

	{#if txn}
		<a class="linked" href="/transactions" onclick={() => { store.clearFilters(); store.openId = txn.id; }}>
			<span>Paid by <b>{M.transactionDisplayName(txn, store.merchantNames)}</b> on {M.formatDate(txn.date)}, ••{txn.last4}</span>
			<span class="num">{M.formatAmount(txn)}</span>
		</a>
	{/if}

	{#if receipt.split?.people?.length}
		<!-- who pays what, at a glance (bug #22) -->
		<ul class="whopays" aria-label="Split">
			<li><b>You</b> <span class="num">{r2(receipt.split.myShare)}</span></li>
			{#each receipt.split.people as p (p.person)}
				<li class:paid={p.settled}><b>{p.person}</b> <span class="num">{r2(p.share)}</span>{#if p.settled}<span class="ok">paid</span>{/if}</li>
			{/each}
			{#if Number(receipt.split.owed) > 0.005}<li class="owed">owed {r2(receipt.split.owed)}</li>{/if}
		</ul>
	{/if}

	{#if receipt.receivedState || receipt.state === 'unmatched'}
		<!-- an online order not filed against a payment yet waits for its delivery here -->
		<ReceivedSect t={{ id: receipt.id, amount: -(Number(receipt.total) || 1), receivedState: receipt.receivedState, receiveBy: receipt.receiveBy, receivedBy: receipt.receivedBy }} bill={receipt} />
	{/if}


	<div class="body" class:nophoto={!hasPhoto}>
		{#if hasPhoto}
			<div class="photos">
			<button class="photo" class:zoom onclick={() => (zoom = !zoom)} aria-label={zoom ? 'Zoom out' : 'Zoom in'}>
				<img src="/api/receipts/{imageId}/image" alt="The receipt" loading="lazy" />
			</button>
			{#if images.length > 1}
				<div class="pages" role="group" aria-label="Images of this bill">
					{#each images as id, i (id)}
						<button class="pg" class:on={imageId === id} aria-label="Image {i + 1} of {images.length}" title={i === 0 ? 'The main bill' : kindOf(id) === 'view' ? 'Another view of this order. Its items are not counted.' : 'A page of this bill'} onclick={() => (shown = i)}>
							<img src="/api/receipts/{id}/image?thumb=1" alt="" loading="lazy" />
						</button>
					{/each}
					{#if imageId !== receipt.id}<span class="kind">{kindOf(imageId) === 'view' ? 'Another view of this order' : 'Page of this bill'}</span>{/if}
					{#if imageId !== receipt.id}<button class="link-sm" title="This screenshot is a different order" onclick={() => { store.unclubReceipt(receipt.id, imageId); shown = 0; }}>Take this one out</button>{/if}
				</div>
			{/if}
			</div>
		{/if}
		<div class="read">
			{#if editing}
				<div class="head-fields">
					<label><span>Shop</span><input bind:value={head.merchant} placeholder="Shop name" /></label>
					<label><span>Date</span><input type="date" bind:value={head.date} /></label>
					<label><span>Total</span><input class="num" bind:value={head.total} inputmode="decimal" /></label>
				</div>
				<BillEditor bind:rows {receipt} target={Number(head.total) || null} saveLabel="Save changes" onsave={saveEdit} oncancel={() => (editing = false)} />
			{:else if slip}
				<BillSlip {receipt} noOriginal split={receipt.split ?? null} sid={splitId} day={txn?.date ?? receipt.date ?? ''} />
			{:else}
				<p class="sub">No items on this bill yet. Use Edit bill to type them.</p>
				{#if receipt.split}
					<!-- no slip to print it on: the split on its own -->
					<div class="split-box">
						<SplitSect sid={splitId} split={receipt.split} {receipt} {title} day={txn?.date ?? receipt.date ?? ''} people />
						<p class="split-note">{receipt.split.onBill ? 'Saved on this bill. It moves to the payment when you link the bill.' : 'Saved on the payment this bill is linked to.'}</p>
					</div>
				{/if}
			{/if}
			<dl>
				{#if editing || !slip}<dt class="b">Total</dt><dd class="num b">{r2(receipt.total)}</dd>{/if}
				{#if receipt.paymentMethod}<dt>Paid by</dt><dd>{receipt.paymentMethod}</dd>{/if}
				{#if receipt.orderId}<dt>Order</dt><dd>{receipt.orderId}</dd>{/if}
				{#if receipt.deliveryDate}<dt>Delivery</dt><dd>{M.formatDate(receipt.deliveryDate)}</dd>{/if}
				{#if receipt.category?.category}<dt>Category</dt><dd>{receipt.category.category}{receipt.category.subcategory ? ' › ' + receipt.category.subcategory : ''}</dd>{/if}
			</dl>
			{#if notes.length > 0}
				<ul class="warn">
					{#each notes as w, i (i)}<li>{w}</li>{/each}
				</ul>
			{/if}
		</div>
	</div>
</article>

<style>
	.cat {
		display: inline-flex;
		align-items: center;
		min-height: 32px;
		padding: 0 12px;
		border-radius: 999px;
		background: var(--chip);
		font-size: 13px;
	}
	.more {
		position: relative;
	}
	.more summary {
		list-style: none;
		cursor: pointer;
		display: inline-flex;
		align-items: center;
	}
	.more summary::-webkit-details-marker {
		display: none;
	}
	.more .menu {
		position: absolute;
		right: 0;
		top: calc(100% + 6px);
		z-index: 5;
		min-width: 220px;
		display: grid;
		padding: 6px;
		border-radius: 12px;
		background: var(--surface);
		box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
		transform-origin: top right;
		animation: pop 160ms cubic-bezier(0.23, 1, 0.32, 1);
	}
	@keyframes pop {
		from {
			opacity: 0;
			transform: scale(0.96);
		}
	}
	.more .item {
		text-align: left;
		padding: 10px 12px;
		border-radius: 8px;
		font-size: 14px;
		color: inherit;
		text-decoration: none;
	}
	.more .item:hover,
	.more .item:focus-visible {
		background: var(--chip);
	}
	.more .item.danger {
		color: var(--debit);
	}
	.whopays {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}
	.whopays li {
		display: inline-flex;
		gap: 6px;
		align-items: center;
		padding: 6px 10px;
		border-radius: 10px;
		background: var(--chip);
		font-size: 13px;
	}
	.whopays li.paid {
		opacity: 0.6;
	}
	.whopays .ok {
		color: var(--credit);
	}
	.whopays .owed {
		background: transparent;
		color: var(--dim-2);
	}
	@media (prefers-reduced-motion: reduce) {
		.more .menu {
			animation: none;
		}
	}
	.kind { font-size: 12px; color: var(--dim-2); padding: 0 8px; }
	.ic { width: 15px; height: 15px; margin-right: 8px; vertical-align: -3px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
	.view {
		display: grid;
		gap: 12px;
		align-content: start;
	}
	header {
		display: flex;
		align-items: center;
		gap: 12px;
	}
	.ttl {
		flex: 1;
		min-width: 0;
		display: grid;
	}
	h2 {
		margin: 0;
		font-size: 17px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.sub {
		font-size: 12px;
		color: var(--dim-2);
		margin: 0;
	}
	.tot {
		display: grid;
		justify-items: end;
		gap: 2px;
	}
	.big {
		font-size: 22px;
		font-weight: 600;
	}
	.state {
		font-size: 11px;
		font-weight: 600;
		padding: 2px 8px;
		border-radius: 7px;
		background: var(--chip);
	}
	.s-unmatched {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.s-linked {
		background: var(--credit-container);
		color: var(--credit);
	}
	.close {
		width: 32px;
		height: 32px;
		border-radius: 8px;
		display: grid;
		place-items: center;
		color: var(--dim-1);
	}
	.close:hover {
		background: var(--fill-hover);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
	.spacer {
		flex: 1;
	}
	.btn {
		min-height: 34px;
		padding: 0 12px;
		border-radius: 8px;
		font-size: 13px;
		font-weight: 600;
		background: var(--chip);
	}
	.btn:hover {
		background: var(--chip-hover);
	}
	.btn.split {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		color: var(--fg);
		text-decoration: none;
	}
	.btn.split svg {
		width: 16px;
		height: 16px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
	}
	.split-box {
		padding: 0 12px 12px;
		border-radius: 12px;
		background: var(--fill-normal, var(--chip));
	}
	.split-box :global(.split-sect) {
		border-top: 0;
		margin-top: 0;
	}
	.split-note {
		margin: 8px 0 0;
		font-size: 11px;
		color: var(--dim-3);
	}
	.btn.primary {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.btn.danger {
		color: var(--debit);
		background: none;
	}
	.btn.danger:hover {
		background: var(--debit-container);
	}
	.linked {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		padding: 8px 12px;
		border-radius: 8px;
		background: var(--credit-container);
		font-size: 13px;
		text-decoration: none;
	}
	/* The amount never breaks after its minus sign (QA R3-7). */
	.linked .num {
		flex: none;
		white-space: nowrap;
	}
	.body {
		display: grid;
		grid-template-columns: minmax(0, 220px) minmax(0, 1fr);
		gap: 16px;
		align-items: start;
	}
	.body.nophoto {
		grid-template-columns: minmax(0, 1fr);
	}
	.photos {
		display: grid;
		gap: 8px;
		min-width: 0;
	}
	.pages {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}
	.pg {
		width: 40px;
		height: 52px;
		padding: 0;
		border-radius: 8px;
		overflow: hidden;
		background: var(--sunken);
		outline: 2px solid transparent;
		outline-offset: 1px;
	}
	.pg.on {
		outline-color: var(--accent);
	}
	.pg img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.link-sm {
		border: 0;
		background: none;
		padding: 0 4px;
		color: var(--dim-2);
		font-size: 12px;
		font-weight: 600;
	}
	.photo {
		display: block;
		padding: 0;
		border-radius: 12px;
		overflow: hidden;
		background: var(--sunken);
		cursor: zoom-in;
		max-height: 520px;
		overflow-y: auto;
	}
	.photo img {
		display: block;
		width: 100%;
	}
	.photo.zoom {
		position: fixed;
		inset: 24px;
		z-index: 60;
		max-height: none;
		cursor: zoom-out;
		box-shadow: var(--elev);
		display: grid;
		place-items: start center;
		background: rgb(0 0 0 / 0.85);
	}
	.photo.zoom img {
		width: auto;
		max-width: 100%;
	}
	.head-fields {
		display: grid;
		grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr) minmax(0, 0.8fr);
		gap: 8px;
	}
	.head-fields label {
		display: grid;
		gap: 4px;
		font-size: 11px;
		font-weight: 600;
		color: var(--dim-3);
	}
	.head-fields input {
		min-width: 0;
		height: 32px;
		padding: 0 8px;
		border-radius: 8px;
		background: var(--raised);
		border: 1px solid transparent;
		font-size: 13px;
		color: var(--fg);
	}
	.head-fields input:focus {
		border-color: var(--accent);
	}
	.read {
		display: grid;
		gap: 12px;
		min-width: 0;
	}
	dl {
		margin: 0;
		display: grid;
		grid-template-columns: 1fr auto;
		gap: 4px 16px;
		font-size: 13px;
	}
	dt {
		color: var(--dim-2);
	}
	dd {
		margin: 0;
		text-align: right;
	}
	.warn {
		margin: 0;
		padding: 8px 12px 8px 28px;
		border-radius: 8px;
		background: color-mix(in srgb, var(--pending) 12%, transparent);
		color: var(--pending);
		font-size: 12px;
	}
	@media (max-width: 899px) {
		.body {
			grid-template-columns: minmax(0, 1fr);
		}
		.photo {
			max-height: 360px;
		}
	}
</style>
