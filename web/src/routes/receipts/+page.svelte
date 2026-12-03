<script lang="ts">
	import { billThumb, productLine } from '#lib/receipts/photo.ts';
	// Receipts (shop bills): add a photo, see what was read, and link each
	// one to the payment it was for. Big screens: list | viewer.
	import { onMount, untrack } from 'svelte';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { store, M } from '#lib/store.svelte.ts';
	import { api } from '#lib/api.ts';
	import { press } from '#lib/motion.ts';
	import Header from '#lib/sections/Header.svelte';
	import ReceiptView from '#lib/receipts/ReceiptView.svelte';
	import BillMachine from '#lib/receipts/BillMachine.svelte';
	import WaitingPhotos from '#lib/receipts/WaitingPhotos.svelte';
	import CatAvatar from '#lib/ui/CatAvatar.svelte';

	type Tab = 'unmatched' | 'linked' | 'cash' | 'ignored' | 'photos' | 'all';
	let tab = $state<Tab>(store.toLink > 0 ? 'unmatched' : 'all');
	// The first tab once the data is in, so a cold load and an in-app visit
	// open the same tab (QA R1-18). A tab the user picked stays.
	let tabSettled = !!store.snap;
	$effect(() => {
		if (tabSettled || !store.snap) return;
		tabSettled = true;
		tab = store.toLink > 0 ? 'unmatched' : 'all';
	});
	const tabs: [Tab, string][] = [
		['unmatched', 'To link'],
		['linked', 'Linked'],
		['cash', 'Cash'],
		['photos', 'With photos'],
		['ignored', 'Not bills'],
		['all', 'All']
	];
	// photos: bills with a product photo on a line (txdb item-photos)
	const inTab = (r: any, t: Tab) => (t === 'all' ? true : t === 'photos' ? !!productLine(r) : r.state === t);
	const count = (t: Tab) => store.receipts.filter((r: any) => inTab(r, t)).length;
	const list = $derived(store.receipts.filter((r: any) => inTab(r, tab)));
	const selId = $derived(page.url.searchParams.get('id'));
	const sel = $derived(selId ? store.receipts.find((r: any) => r.id === selId) : store.wide ? list[0] : null);
	// Phone: opening a receipt adds a history entry, so Back closes it and
	// stays on Receipts (QA R1-5). Big screens switch in place.
	let pushed = false;
	const open = (id: string | null) => {
		if (!store.wide && id && !selId) {
			pushed = true;
			return goto(`/receipts?id=${id}`);
		}
		if (!store.wide && !id && pushed) {
			pushed = false;
			history.back();
			return;
		}
		return goto(id ? `/receipts?id=${id}` : '/receipts', { replaceState: true });
	};

	let reader = $state<{ reader: boolean; inbox: string } | null>(null);
	let fileEl = $state<HTMLInputElement>();
	onMount(async () => {
		reader = await api.get<any>('/receipts/reader').catch(() => null);
		if ((reader as any)?.scanning) store.scanning = true;
	});
	async function add(e: Event) {
		const files = [...((e.currentTarget as HTMLInputElement).files ?? [])];
		for (const f of files) await store.uploadReceipt(f);
		if (fileEl) fileEl.value = '';
	}
	const scanLines = $derived(store.jobLines['scan'] ?? []);
	// Hidden by its close button; a new scan shows it again.
	let machineHidden = $state(false);
	$effect(() => {
		if (store.scanning) machineHidden = false;
	});
	const r2 = (n: number) => '₹' + M.formatGrouped(Math.abs(Number(n) || 0));
	// Club: the screenshots of one order made into one bill (txdb clubs).
	let clubbing = $state(false);
	let picked = $state<string[]>([]);
	const togglePick = (id: string) => (picked = picked.includes(id) ? picked.filter((x) => x !== id) : [...picked, id]);
	function clubPicked(kind: 'page' | 'view' = 'page') {
		if (picked.length < 2) return;
		const main = store.clubMain(picked);
		store.clubReceipts(main, picked.filter((id) => id !== main), kind);
		clubbing = false;
		picked = [];
		open(main);
	}
	// "Join another bill" in a bill's view opens this page with that bill already picked
	$effect(() => {
		const id = page.url.searchParams.get('club');
		if (id) untrack(() => { clubbing = true; picked = [id]; tab = 'all'; });
	});
	const byRid = (id: string) => store.receipts.find((r: any) => r.id === id);
	const when = (r: any) => (r?.date ? M.formatDate(r.date) : 'No date') + (r?.time ? ' · ' + M.formatClock(r.time) : '');
	const txnName = (r: any) => {
		const t = r.transactionId ? store.transactions.find((x: any) => x.id === r.transactionId) : null;
		return t ? M.transactionDisplayName(t, store.merchantNames) : '';
	};
</script>

<svelte:head><title>Receipts · pennywise</title></svelte:head>

<main class="page" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="top">
		<div>
			<h1>Receipts</h1>
			<p class="lead">Photos of shop bills. Link each one to the payment it was for.</p>
		</div>
		<div class="add">
			<input bind:this={fileEl} type="file" accept="image/*" multiple hidden onchange={add} />
			<button class="btn" class:on={clubbing} use:press title="Make the screenshots of one order into one bill" onclick={() => { clubbing = !clubbing; picked = []; }}>{clubbing ? 'Cancel' : 'Club bills'}</button>
			<button class="btn primary" use:press onclick={() => fileEl?.click()}>Add receipt</button>
		</div>
	</header>

	<WaitingPhotos />
	{#if store.scanning || (scanLines.length && !machineHidden)}
		<BillMachine lines={scanLines} scanning={store.scanning} onclose={() => (machineHidden = true)} />
	{:else if reader && !reader.reader}
		<p class="note">Photos are saved, but the receipt reader is not set up on this PC, so nothing is read yet. You can still link a receipt by hand.</p>
	{/if}

	{#if clubbing}
		<div class="clubbar" role="status">
			<span>Pick the bills of one order ({picked.length} picked). The one with the total or the link keeps them. Then say how they belong together:</span>
			<span class="acts">
				<button class="btn primary" disabled={picked.length < 2} title="Pages of one bill: the items of all of them count" onclick={() => clubPicked('page')}>Part of the same bill</button>
				<button class="btn" disabled={picked.length < 2} title="The same order seen another way, for example the shop's invoice and the app's order screen. It adds details and photos. Its items count once." onclick={() => clubPicked('view')}>Another view of it</button>
			</span>
		</div>
	{:else}
		{#each store.clubSuggestions.slice(0, 3) as c (c.mainId + c.pageId)}
			{@const a = byRid(c.mainId)}
			{@const b = byRid(c.pageId)}
			<section class="card same" aria-label="Same order?">
				<div class="pair">
					{#each [a, b] as r (r.id)}
						<button class="half" onclick={() => open(r.id)} title="Open this bill">
							{#if r.thumbPath || r.storedPath || productLine(r)}<img class="pthumb" class:product={!!productLine(r)} src={billThumb(r)} alt="" loading="lazy" />{/if}
							<span class="info">
								<span class="name">{r.merchant || r.platform || 'Receipt'}</span>
								<span class="sub">{when(r)}{r.total != null ? ' · ' + r2(r.total) : ''}{(r.items ?? []).length ? ` · ${r.items.length} item${r.items.length === 1 ? '' : 's'}` : ''}</span>
							</span>
						</button>
					{/each}
				</div>
				<div class="ask">
					<span><b>Same order?</b> <span class="sub">{c.why === 'same order id' ? 'Both show the same order id.' : 'Taken minutes apart, and one is not complete.'}</span></span>
					<span class="acts">
						<button class="btn primary" title="Pages of one bill: the items of both count" onclick={() => { store.clubReceipts(c.mainId, [c.pageId], 'page'); open(c.mainId); }}>Part of the same bill</button>
						<button class="btn" title="The same order seen another way, for example the app's order screen. It adds details. Its items count once." onclick={() => { store.clubReceipts(c.mainId, [c.pageId], 'view'); open(c.mainId); }}>Another view of it</button>
						<button class="btn" onclick={() => store.notSameOrder(c.mainId, c.pageId)}>Not the same</button>
					</span>
				</div>
			</section>
		{/each}
	{/if}

	<nav class="tabs" aria-label="Receipt groups">
		{#each tabs as [t, label] (t)}
			<button class:on={tab === t} use:press onclick={() => { tabSettled = true; tab = t; }}>{label} <span class="n">{count(t)}</span></button>
		{/each}
	</nav>

	<div class="split" class:open={!!sel}>
		<section class="card list" aria-label="Receipts">
			{#if list.length === 0}
				<p class="empty">{tab === 'unmatched' ? 'Every receipt is linked.' : 'No receipts here.'}</p>
			{:else}
				<ul>
					{#each list as r (r.id)}
						<li>
							<button class:current={!clubbing && sel?.id === r.id} class:picked={clubbing && picked.includes(r.id)} aria-pressed={clubbing ? picked.includes(r.id) : undefined} onclick={() => (clubbing ? togglePick(r.id) : open(r.id))}>
								{#if clubbing}<span class="tick" aria-hidden="true">{picked.includes(r.id) ? '✓' : ''}</span>{/if}
								{#if r.thumbPath || r.storedPath}
									<span class="tw"><img class="thumb" class:product={!!productLine(r)} src={billThumb(r)} alt="" loading="lazy" onload={(e) => (e.currentTarget as HTMLImageElement).classList.add("loaded")} />{#if productLine(r)}<img class="billb" src="/api/receipts/{r.id}/image?thumb=1" alt="" loading="lazy" title="The original bill" />{/if}</span>
								{:else}
									<CatAvatar category={r.category?.category} amount={-1} size={40} />
								{/if}
								<span class="info">
									<span class="name">{r.merchant || txnName(r) || 'Receipt'}</span>
									<span class="sub">{r.date ? M.formatDate(r.date) : 'No date'}{r.state === 'linked' && txnName(r) ? ' · ' + txnName(r) : ''}{r.pages?.length ? ` · ${r.pages.length + 1} images` : ''}{r.receivedState === 'waiting' ? ' · ' + M.receivedChip(r, store.today) : ''}{r.split ? ' · ' + M.billSplitLine(r.split) : ''}{r.needsReview ? ' · check' : ''}</span>
								</span>
								<span class="right">
									<span class="num">{r2(r.total)}</span>
									<span class="st s-{r.state}">{({ unmatched: 'to link', linked: 'linked', cash: 'cash', ignored: 'not a bill' } as Record<string, string>)[r.state] ?? r.state}</span>
								</span>
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</section>
		{#if sel}
			<section class="card viewer" aria-label="Receipt">
				{#key sel.id}
					<ReceiptView receipt={sel} onclose={store.wide ? undefined : () => open(null)} />
				{/key}
			</section>
		{/if}
	</div>
</main>

<style>
	.page {
		width: min(100%, 560px);
		margin: 0 auto;
		padding: 12px 12px 48px;
		display: grid;
		gap: 12px;
	}
	.page.wide {
		width: 100%;
		max-width: var(--page-max);
		padding: var(--s-4) 28px var(--s-8);
	}
	.top {
		display: flex;
		align-items: flex-end;
		justify-content: space-between;
		gap: 12px;
	}
	h1 {
		margin: 0;
		font-size: var(--t-xl);
	}
	.lead {
		margin: 2px 0 0;
		font-size: 13px;
		color: var(--dim-2);
	}
	.btn {
		min-height: 40px;
		padding: 0 16px;
		border-radius: 12px;
		font-size: 14px;
		font-weight: 700;
		background: var(--chip);
	}
	.btn.primary {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.add .btn {
		white-space: nowrap;
	}
	.btn:disabled {
		opacity: 0.45;
	}
	.btn.on {
		background: var(--row-selected);
	}
	.add {
		display: flex;
		gap: 8px;
	}
	.scan {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 12px;
		border-radius: 12px;
		background: var(--accent-container);
		color: var(--accent-text);
		font-size: 13px;
	}
	.msg {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.spinner {
		width: 14px;
		height: 14px;
		border-radius: 50%;
		border: 2px solid currentColor;
		border-right-color: transparent;
		animation: spin 800ms linear infinite;
		flex: none;
	}
	@keyframes spin {
		to {
			transform: rotate(1turn);
		}
	}
	.note {
		margin: 0;
		font-size: 13px;
		color: var(--dim-2);
	}
	.clubbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		padding: 10px 12px;
		border-radius: 12px;
		background: var(--sunken);
		color: var(--fg);
		font-size: 13px;
		font-weight: 600;
	}
	.same {
		display: grid;
		gap: 10px;
	}
	.pair {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 8px;
	}
	.half {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
		padding: 6px;
		border-radius: 10px;
		background: var(--sunken);
		text-align: left;
	}
	.pthumb {
		width: 48px;
		height: 64px;
		border-radius: 8px;
		object-fit: cover;
		flex: none;
		background: var(--sunken);
	}
	.same .ask {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		flex-wrap: wrap;
		font-size: 13px;
	}
	.same .acts {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.tick {
		width: 22px;
		height: 22px;
		flex: none;
		display: grid;
		place-items: center;
		border-radius: 50%;
		border: 2px solid var(--dim-3);
		font-size: 12px;
		font-weight: 800;
	}
	li button.picked {
		background: var(--row-selected);
	}
	li button.picked .tick {
		border-color: var(--accent);
		background: var(--accent);
		color: var(--on-accent, #fff);
	}
	.tabs {
		display: flex;
		gap: 4px;
		flex-wrap: wrap;
	}
	.tabs button {
		height: 32px;
		padding: 0 12px;
		border-radius: 10px;
		font-size: 13px;
		font-weight: 600;
		color: var(--dim-1);
		background: var(--chip);
	}
	/* Phone: one row that scrolls sideways, 44 px targets (QA R1-18, R1-9). */
	.page:not(.wide) .tabs {
		flex-wrap: nowrap;
		overflow-x: auto;
		scrollbar-width: none;
	}
	.page:not(.wide) .tabs button {
		flex: none;
		height: 44px;
	}
	.tabs button.on {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.n {
		margin-left: 4px;
		opacity: 0.75;
	}
	.split {
		display: grid;
		gap: var(--s-3);
		align-items: start;
	}
	.page.wide .split {
		grid-template-columns: minmax(0, 420px) minmax(0, 1fr);
	}
	.page:not(.wide) .split.open .list {
		display: none;
	}
	.viewer {
		position: sticky;
		top: 12px;
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 2px;
	}
	li button {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 6px 8px;
		border-radius: 10px;
		text-align: left;
		transition: background-color var(--t-fast) var(--ease-out);
	}
	@media (hover: hover) {
		li button:hover {
			background: var(--fill-hover);
		}
	}
	li button.current {
		background: var(--row-selected);
	}
	.thumb {
		width: 40px;
		height: 40px;
		border-radius: 8px;
		object-fit: cover;
		flex: none;
		background: var(--sunken);
	}
	.info {
		flex: 1;
		min-width: 0;
		display: grid;
	}
	.name {
		font-size: 14px;
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.sub {
		font-size: 12px;
		color: var(--dim-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.right {
		display: grid;
		justify-items: end;
		gap: 2px;
		font-size: 13px;
		font-weight: 700;
	}
	.st {
		font-size: 11px;
		font-weight: 700;
		padding: 1px 7px;
		border-radius: 7px;
		background: var(--chip);
		color: var(--dim-1);
	}
	.s-unmatched {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.s-linked {
		background: var(--credit-container);
		color: var(--credit);
	}
	.empty {
		margin: 8px;
		color: var(--dim-2);
		font-size: 14px;
	}
	/* Thumbnails fade and sharpen in as they arrive. */
	.thumb {
		opacity: 0;
		filter: blur(6px);
		transform: scale(1.03);
		transition:
			opacity var(--t-xslow) var(--ease-out),
			filter var(--t-xslow) var(--ease-out),
			transform var(--t-xslow) var(--ease-out);
	}
	.tw { position: relative; flex: none; display: inline-flex; }
	.billb { position: absolute; right: -4px; bottom: -4px; width: 16px; height: 20px; border-radius: 3px; object-fit: cover; box-shadow: 0 0 0 2px var(--surface, #111); background: #fff; }
	.thumb:global(.loaded) {
		opacity: 1;
		filter: none;
		transform: none;
	}
</style>
