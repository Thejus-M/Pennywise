<script lang="ts">
	import ZoomImage from '#lib/ui/ZoomImage.svelte';
	import { api } from '#lib/api.ts';
	// One receipt: what was read from it (the photo opens from the header), the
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

	// the photo: a small thumbnail in the header that opens large in a dialog
	let photoDlg = $state<HTMLDialogElement>();
	// More: a plain list of buttons in a <details>; it closes after a pick, on Escape and on a click outside
	let moreEl = $state<HTMLDetailsElement>();
	const closeMore = () => moreEl?.removeAttribute('open');
	function moreKeys(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !moreEl?.open) return;
		closeMore();
		moreEl.querySelector('summary')?.focus();
	}
	function outside(e: PointerEvent) {
		if (moreEl?.open && !moreEl.contains(e.target as Node)) closeMore();
	}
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
	// Compare: the photo and the read bill side by side, half and half, to check one against the other
	// (bug #37). Remembered on this device.
	let compare = $state((() => { try { return localStorage.getItem('pw.billCompare') === '1'; } catch { return false; } })());
	function toggleCompare() {
		compare = !compare;
		try { localStorage.setItem('pw.billCompare', compare ? '1' : '0'); } catch { /* private window */ }
	}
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

<svelte:window onpointerdown={outside} onkeydown={moreKeys} />

<article class="view">
	<header>
		{#if hasPhoto}
			<button class="thumb" aria-label="Show the photo of the bill" onclick={() => photoDlg?.showModal()}>
				<img src="/api/receipts/{receipt.id}/image?thumb=1" alt="" />
				{#if images.length > 1}<span class="count">{images.length}</span>{/if}
			</button>
		{:else}
			<CatAvatar category={receipt.category?.category} amount={-1} size={40} />
		{/if}
		<div class="ttl">
			<h2>{title}</h2>
			<span class="sub">{receipt.date ? M.formatDate(receipt.date) : 'No date'}{receipt.time ? ' · ' + M.formatClock(receipt.time) : ''}{receipt.platform ? ' · ' + receipt.platform : ''}</span>
		</div>
		<div class="tot">
			<span class="num big">{r2(receipt.total)}</span>
			<span class="state s-{receipt.state}">{stateText[receipt.state] ?? receipt.state}</span>
		</div>
		{#if hasPhoto}<button class="close hit" class:on={compare} aria-pressed={compare} aria-label="Compare the photo with the read bill" title="Photo and read bill side by side" onclick={toggleCompare}><Icon name="compare" /></button>{/if}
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
				<span class="cat" class:suggested={receipt.category.source !== 'user'} title={receipt.category.source === 'user' ? 'Your category' : 'Suggested from the bill and its time'}>{receipt.category.category}{receipt.category.subcategory ? ' › ' + receipt.category.subcategory : ''}{receipt.category.source === 'user' ? '' : ' (suggested)'}</span>
			{/if}
			<span class="spacer"></span>
			<details class="more" bind:this={moreEl}>
				<summary class="btn">More</summary>
				<!-- each pick closes the list (a click bubbles up to here) -->
				<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
				<div class="menu" onclick={(e) => (e.target as Element).closest('.item') && closeMore()}>
					<button class="item" onclick={startEdit}>Edit bill</button>
					{#if (receipt.items ?? []).length && (receipt.storedPath || receipt.thumbPath || receipt.imageSaved)}<button class="item" disabled={cropping} onclick={recrop}>{cropping ? 'Cropping…' : 'Re-crop item photos'}</button>{/if}
					<a class="item" href="/receipts?club={encodeURIComponent(receipt.id)}">Join another bill</a>
					{#if canSplit && !receipt.split && store.cashewTracks}<a class="item" href="/split/{splitId}?import=1">Import split from Cashew</a>{/if}
					{#if receipt.pages?.length}<button class="item" onclick={() => store.unclubReceipt(receipt.id)}>Unclub</button>{/if}
					{#if receipt.state === 'unmatched' && !receipt.receivedState}<button class="item" title="Ask &quot;Received?&quot; a week after buying, or on the bill's delivery date" onclick={() => store.setOnline(receipt.id, 'on')}>Track the delivery</button>{/if}
					{#if receipt.state !== 'cash'}<button class="item" onclick={() => store.receiptCash(receipt.id)}>Paid in cash</button>{/if}
					{#if receipt.state !== 'ignored'}<button class="item" onclick={() => store.receiptIgnore(receipt.id)}>Not a bill</button>{/if}
					<button class="item danger" bind:this={removeBtn} onclick={remove}>{armed ? 'Click again to remove' : 'Remove'}</button>
				</div>
			</details>
		</div>
	{/if}

	{#if txn}
		<a class="linked" href="/transactions?open={encodeURIComponent(txn.id)}" onclick={(e) => { e.preventDefault(); store.openTransaction(txn.id); }}>
			<span>Paid by <b>{M.transactionDisplayName(txn, store.merchantNames)}</b> on {M.formatDate(txn.date)}, ••{txn.last4}</span>
			<span class="num">{M.formatAmount(txn)}</span>
		</a>
	{/if}

	{#if receipt.split?.people?.length}
		{@const open = receipt.split.people.filter((p: any) => !p.settled)}
		<!-- who pays what, in one line; each person and the Mark paid buttons are on the slip (bug #22) -->
		<p class="whopays">
			<span>Your share <b class="num">{r2(receipt.split.myShare)}</b></span>
			<span>Split with {receipt.split.people.length}</span>
			{#if Number(receipt.split.owed) > 0.005}<span class="owed">{open.length} owe you <b class="num">{r2(receipt.split.owed)}</b></span>{:else}<span class="ok">All paid back</span>{/if}
		</p>
	{/if}

	{#if receipt.receivedState}
		<!-- an online order waits for its delivery here; More has "Track the delivery" to start it -->
		<ReceivedSect t={{ id: receipt.id, amount: -(Number(receipt.total) || 1), receivedState: receipt.receivedState, receiveBy: receipt.receiveBy, receivedBy: receipt.receivedBy }} bill={receipt} />
	{/if}


	<dialog class="photo-dlg" bind:this={photoDlg} aria-label="Photo of the bill" onclick={(e) => e.target === photoDlg && photoDlg?.close()}>
		<div class="dlg-bar">
			{#if images.length > 1}
				<div class="pages" role="group" aria-label="Images of this bill">
					{#each images as id, i (id)}
						<button class="pg" class:on={imageId === id} aria-label="Image {i + 1} of {images.length}" aria-pressed={imageId === id} title={i === 0 ? 'The main bill' : kindOf(id) === 'view' ? 'Another view of this order. Its items are not counted.' : 'A page of this bill'} onclick={() => (shown = i)}>
							<img src="/api/receipts/{id}/image?thumb=1" alt="" loading="lazy" />
						</button>
					{/each}
					{#if imageId !== receipt.id}<span class="kind">{kindOf(imageId) === 'view' ? 'Another view of this order' : 'Page of this bill'}</span>
						<button class="link-sm" title="This screenshot is a different order" onclick={() => { store.unclubReceipt(receipt.id, imageId); shown = 0; }}>Take this one out</button>{/if}
				</div>
			{/if}
			<span class="spacer"></span>
			<button class="close hit" aria-label="Close" onclick={() => photoDlg?.close()}><Icon name="close" /></button>
		</div>
		<div class="big-photo"><ZoomImage src="/api/receipts/{imageId}/image" alt="The bill" rotate={imageId === receipt.id ? receipt.rotation || 0 : 0} /></div>
	</dialog>

		<div class="cmp" class:on={compare && hasPhoto}>
		{#if compare && hasPhoto}
			<div class="cmp-photo" role="region" aria-label="Photo of the bill">
				{#if images.length > 1}
					<div class="pages" role="group" aria-label="Images of this bill">
						{#each images as id, i (id)}
							<button class="pg" class:on={imageId === id} aria-label="Image {i + 1} of {images.length}" aria-pressed={imageId === id} onclick={() => (shown = i)}>
								<img src="/api/receipts/{id}/image?thumb=1" alt="" loading="lazy" />
							</button>
						{/each}
					</div>
				{/if}
				<div class="cmp-img"><ZoomImage src="/api/receipts/{imageId}/image" alt="The bill" rotate={imageId === receipt.id ? receipt.rotation || 0 : 0} /></div>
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
				<BillSlip {receipt} noOriginal full split={receipt.split ?? null} sid={splitId} day={txn?.date ?? receipt.date ?? ''} />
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
				{#if receipt.paymentMethod && !slip}<dt>Paid by</dt><dd>{receipt.paymentMethod}</dd>{/if}
				{#if receipt.orderId}<dt>Order</dt><dd>{receipt.orderId}</dd>{/if}
				{#if receipt.deliveryDate}<dt>Delivery</dt><dd>{M.formatDate(receipt.deliveryDate)}</dd>{/if}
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
	/* compare: photo | read bill, each half and each scrolling on its own; on a phone top | bottom */
	.cmp.on {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: 12px;
		height: calc(100dvh - 160px);
		min-height: 420px;
	}
	.cmp.on > .cmp-photo,
	.cmp.on > .read {
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
	}
	.cmp-photo {
		display: grid;
		align-content: start;
		gap: 8px;
		border-radius: 12px;
		background: var(--sunken, var(--chip));
		padding: 8px;
	}
	/* the photo takes all the room the page switcher leaves */
	.cmp.on > .cmp-photo {
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}
	.cmp-img {
		flex: 1;
		min-height: 0;
	}
	@media (max-width: 700px) {
		.cmp.on {
			grid-template-columns: minmax(0, 1fr);
			grid-template-rows: minmax(0, 1fr) minmax(0, 1fr);
		}
	}
	.close.on {
		color: var(--accent-text);
		background: var(--accent-container);
	}
	.cat.suggested {
		background: none;
		box-shadow: inset 0 0 0 1px var(--chip);
		color: var(--dim-1);
	}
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
	.more .item:focus-visible,
	.more summary:focus-visible {
		background: var(--chip);
	}
	.more .item.danger {
		color: var(--debit);
	}
	.whopays {
		margin: 0;
		display: flex;
		flex-wrap: wrap;
		gap: 4px 16px;
		font-size: 13px;
		color: var(--dim-1);
	}
	.whopays b {
		color: var(--fg);
		font-weight: 600;
	}
	.whopays .owed b {
		color: var(--debit);
	}
	.whopays .ok {
		color: var(--credit);
	}
	.thumb {
		position: relative;
		flex: none;
		width: 40px;
		height: 52px;
		padding: 0;
		border-radius: 8px;
		overflow: hidden;
		background: var(--sunken);
		cursor: zoom-in;
	}
	.thumb img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}
	.thumb .count {
		position: absolute;
		right: 2px;
		bottom: 2px;
		padding: 0 4px;
		border-radius: 6px;
		background: rgb(0 0 0 / 0.7);
		color: #fff;
		font-size: 10px;
		font-weight: 600;
	}
	.photo-dlg {
		width: min(960px, calc(100vw - 32px));
		max-height: calc(100dvh - 32px);
		padding: 0;
		border: 0;
		border-radius: 12px;
		background: var(--surface);
		color: var(--fg);
		overflow: auto;
	}
	.photo-dlg::backdrop {
		background: rgb(0 0 0 / 0.75);
	}
	.photo-dlg[open] {
		animation: pop 180ms cubic-bezier(0.23, 1, 0.32, 1);
	}
	.dlg-bar {
		position: sticky;
		top: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px;
		background: var(--surface);
	}
	.big-photo {
		height: min(80dvh, 1100px);
		width: min(92vw, 900px);
		margin: 0 auto;
	}
	@media (prefers-reduced-motion: reduce) {
		.more .menu,
		.photo-dlg[open] {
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
	/* two lines before it cuts: a long shop name stays readable on a phone */
	h2 {
		margin: 0;
		font-size: 17px;
		line-height: 1.3;
		overflow: hidden;
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow-wrap: anywhere;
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
</style>
