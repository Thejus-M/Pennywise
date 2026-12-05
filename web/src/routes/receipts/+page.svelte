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
	import Icon from '#lib/ui/Icon.svelte';

	type Tab = 'unmatched' | 'owed' | 'nocat' | 'linked' | 'cash' | 'ignored' | 'photos' | 'all';
	let tab = $state<Tab>(store.toLink > 0 ? 'unmatched' : 'all');
	// The first tab once the data is in, so a cold load and an in-app visit
	// open the same tab (QA R1-18). A tab the user picked stays.
	let tabSettled = !!store.snap;
	$effect(() => {
		if (tabSettled || !store.snap) return;
		tabSettled = true;
		tab = store.toLink > 0 ? 'unmatched' : 'all';
	});
	// the three things bills are for first: link to a payment, money friends owe, a category
	const tabs: [Tab, string][] = [
		['unmatched', 'To link'],
		['owed', 'Owed to me'],
		['nocat', 'No category'],
		['linked', 'Linked'],
		['cash', 'Cash'],
		['photos', 'With photos'],
		['ignored', 'Not bills'],
		['all', 'All']
	];
	// photos: bills with a product photo on a line (txdb item-photos)
	const inTab = (r: any, t: Tab) =>
		t === 'all' ? true
		: t === 'photos' ? !!productLine(r)
		: t === 'owed' ? Number(r.split?.owed) > 0.005
		: t === 'nocat' ? r.state !== 'ignored' && !r.category?.category
		: r.state === t;
	const count = (t: Tab) => store.receipts.filter((r: any) => inTab(r, t)).length;
	// search: shop, the payment's name, any item, anyone the bill is split with
	let q = $state('');
	const hay = (r: any) =>
		[r.merchant, r.platform, txnName(r), ...(r.items ?? []).map((i: any) => i.description), ...(r.split?.people ?? []).map((p: any) => p.person ?? p)]
			.filter(Boolean).join(' ').toLowerCase();
	const list = $derived.by(() => {
		const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
		return store.receipts.filter((r: any) => inTab(r, words.length ? 'all' : tab) && (!words.length || words.every((w) => hay(r).includes(w))));
	});
	// month groups, newest first: a long list folds to one line per month
	const groups = $derived.by(() => {
		const by = new Map<string, any[]>();
		for (const r of list) {
			const k = (r.date ?? '').slice(0, 7) || 'none';
			if (!by.has(k)) by.set(k, []);
			by.get(k)!.push(r);
		}
		return [...by.entries()]
			.sort((a, b) => (a[0] === 'none' ? 1 : b[0] === 'none' ? -1 : b[0].localeCompare(a[0])))
			.map(([k, rs]) => ({ key: k, label: k === 'none' ? 'No date' : M.monthLabel(k), rows: rs, total: rs.reduce((s: number, r: any) => s + (Number(r.total) || 0), 0) }));
	});
	let folded = $state<Record<string, boolean>>({});
	// open by default: the newest month, every month while searching, and every month of a short list
	const isOpen = (k: string, i: number) => (folded[k] === undefined ? !!q.trim() || i === 0 || list.length <= 20 : !folded[k]);
	const selId = $derived(page.url.searchParams.get('id'));
	const sel = $derived(selId ? store.receipts.find((r: any) => r.id === selId) : store.wide ? list[0] : null);
	// Phone: opening a receipt adds a history entry, so Back closes it and
	// stays on Receipts (QA R1-5). Big screens switch in place.
	let pushed = false;
	const open = (id: string | null) => {
		if (!store.wide && id && !selId) {
			pushed = true;
			// the bill opens as a sheet over the list: the list must stay where it was (bug #31)
			return goto(`/receipts?id=${id}`, { reset: false });
		}
		if (!store.wide && !id && pushed) {
			pushed = false;
			history.back();
			return;
		}
		// noScroll: picking a bill must not jump the list back to the top (bug #19)
		return goto(id ? `/receipts?id=${id}` : '/receipts', { replace: true, reset: false });
	};

	// while the phone sheet is open the page under it must not scroll
	$effect(() => {
		const lock = !store.wide && !!sel;
		document.documentElement.style.overflow = lock ? 'hidden' : '';
		return () => (document.documentElement.style.overflow = '');
	});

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
		<h1>Receipts</h1>
		<div class="add">
			<input bind:this={fileEl} type="file" accept="image/*" multiple hidden onchange={add} />
			<WaitingPhotos />
			<button class="icon-btn" class:on={clubbing} use:press aria-pressed={clubbing}
				aria-label={clubbing ? 'Stop clubbing bills' : 'Club bills: make the screenshots of one order into one bill'}
				title={clubbing ? 'Cancel' : 'Club bills: make the screenshots of one order into one bill'}
				onclick={() => { clubbing = !clubbing; picked = []; }}>
				<Icon name={clubbing ? 'close' : 'layers'} size={20} />
			</button>
			<button class="icon-btn primary" use:press aria-label="Add receipt" title="Add receipt" onclick={() => fileEl?.click()}>
				<Icon name="plus" size={20} />
			</button>
		</div>
		<p class="lead">Photos of shop bills. Link each one to the payment it was for.</p>
	</header>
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
						<!-- three equal icon buttons with a short word: they line up at any width -->
						<button class="pick primary" title="Pages of one bill: the items of both count" onclick={() => { store.clubReceipts(c.mainId, [c.pageId], 'page'); open(c.mainId); }}><Icon name="layers" size={18} />Same bill</button>
						<button class="pick" title="The same order seen another way, for example the app's order screen. It adds details. Its items count once." onclick={() => { store.clubReceipts(c.mainId, [c.pageId], 'view'); open(c.mainId); }}><Icon name="photos" size={18} />Another view</button>
						<button class="pick" title="These are two different orders" onclick={() => store.notSameOrder(c.mainId, c.pageId)}><Icon name="close" size={18} />Not the same</button>
					</span>
				</div>
			</section>
		{/each}
	{/if}

	<div class="find">
		<input type="search" bind:value={q} placeholder="Search shop, item or person" aria-label="Search receipts" />
	</div>
	<nav class="tabs" aria-label="Receipt groups">
		{#each tabs as [t, label] (t)}
			<button class:on={tab === t} use:press onclick={() => { tabSettled = true; tab = t; }}>{label} <span class="n">{count(t)}</span></button>
		{/each}
	</nav>

	<div class="split" class:open={!!sel}>
		<section class="card list" aria-label="Receipts">
			{#if list.length === 0}
				<p class="empty">{q.trim() ? 'No bill matches.' : tab === 'unmatched' ? 'Every receipt is linked.' : 'No receipts here.'}</p>
			{:else}
				{#each groups as g, gi (g.key)}
				{@const gOpen = isOpen(g.key, gi)}
				<button class="month" aria-expanded={gOpen} onclick={() => (folded = { ...folded, [g.key]: gOpen })}>
					<span class="chev" class:open={gOpen} aria-hidden="true">›</span>
					<span class="ml">{g.label}</span>
					<span class="mc">{g.rows.length} bill{g.rows.length === 1 ? '' : 's'}</span>
					<span class="mt num">{r2(g.total)}</span>
				</button>
				{#if gOpen}
				<ul>
					{#each g.rows as r (r.id)}
						<li>
							<button class:current={!clubbing && sel?.id === r.id} class:picked={clubbing && picked.includes(r.id)} aria-pressed={clubbing ? picked.includes(r.id) : undefined} onclick={() => (clubbing ? togglePick(r.id) : open(r.id))}>
								{#if clubbing}<span class="tick" aria-hidden="true">{picked.includes(r.id) ? '✓' : ''}</span>{/if}
								{#if r.thumbPath || r.storedPath}
									<span class="tw"><img class="thumb" class:product={!!productLine(r)} src={billThumb(r)} alt="" loading="lazy" onload={(e) => (e.currentTarget as HTMLImageElement).classList.add("loaded")} />{#if productLine(r)}<img class="billb" src="/api/receipts/{r.id}/image?thumb=1" alt="" loading="lazy" title="The original bill" />{/if}</span>
								{:else}
									<CatAvatar category={r.category?.category} amount={-1} size={36} />
								{/if}
								<span class="info">
									<span class="name">{r.merchant || txnName(r) || 'Receipt'}</span>
									<span class="sub">{r.date ? M.formatDate(r.date) : 'No date'}{r.category?.category ? ' · ' + r.category.category : ''}{r.pages?.length ? ` · ${r.pages.length + 1} images` : ''}{r.receivedState === 'waiting' ? ' · ' + M.receivedChip(r, store.today) : ''}{r.split ? ' · ' + M.billSplitLine(r.split) : ''}{r.needsReview ? ' · check' : ''}</span>
								</span>
								<span class="right">
									<span class="num">{r2(r.total)}</span>
									{#if q.trim() || !['unmatched', 'linked', 'cash', 'ignored'].includes(tab)}<span class="st s-{r.state}">{({ unmatched: 'to link', linked: 'linked', cash: 'cash', ignored: 'not a bill' } as Record<string, string>)[r.state] ?? r.state}</span>{/if}
								</span>
							</button>
						</li>
					{/each}
				</ul>
				{/if}
				{/each}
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
	.find {
		position: sticky;
		top: 0;
		z-index: 2;
		background: var(--bg);
		padding: 4px 0;
	}
	.find input {
		width: 100%;
		min-height: 40px;
		padding: 0 14px;
		border-radius: 12px;
		border: 1px solid transparent;
		background: var(--chip);
		color: inherit;
		font: inherit;
	}
	.find input:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 1px;
	}
	.month {
		display: grid;
		grid-template-columns: 14px 1fr auto auto;
		align-items: center;
		gap: 10px;
		width: 100%;
		min-height: 40px;
		padding: 0 12px;
		border-radius: 10px;
		text-align: left;
		font-weight: 600;
	}
	.month:hover {
		background: var(--chip);
	}
	.chev {
		display: inline-block;
		transition: transform 160ms cubic-bezier(0.23, 1, 0.32, 1);
	}
	.chev.open {
		transform: rotate(90deg);
	}
	.mc {
		color: var(--dim-2);
		font-weight: 400;
		font-size: 13px;
	}
	@media (prefers-reduced-motion: reduce) {
		.chev {
			transition: none;
		}
	}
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
	/* title and its icon actions on one line, the help text under them at full width */
	.top {
		display: grid;
		grid-template-columns: 1fr auto;
		align-items: center;
		column-gap: 12px;
		row-gap: 2px;
	}
	.top .lead {
		grid-column: 1 / -1;
	}
	.icon-btn {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		border-radius: 12px;
		background: var(--chip);
	}
	.icon-btn.primary {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.icon-btn.on {
		background: var(--row-selected);
	}
	.icon-btn:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 2px;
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
		font-weight: 600;
		background: var(--chip);
	}
	.btn.primary {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.btn:disabled {
		opacity: 0.45;
	}
	.btn.on {
		background: var(--row-selected);
	}
	.add {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	.scan {
		display: flex;
		align-items: center;
		gap: 12px;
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
		padding: 12px 12px;
		border-radius: 12px;
		background: var(--sunken);
		color: var(--fg);
		font-size: 13px;
		font-weight: 600;
	}
	.same {
		display: grid;
		gap: 12px;
	}
	.pair {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		gap: 8px;
	}
	.half {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
		padding: 6px 8px;
		border-radius: 8px;
		background: var(--sunken);
		text-align: left;
	}
	.pthumb {
		width: 32px;
		height: 40px;
		border-radius: 8px;
		object-fit: cover;
		flex: none;
		background: var(--sunken);
	}
	.same .ask {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		font-size: 13px;
	}
	.same .acts {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
		width: 100%;
	}
	.page.wide .same .acts {
		width: auto;
		min-width: 420px;
	}
	.pick {
		display: grid;
		justify-items: center;
		gap: 4px;
		padding: 10px 6px;
		border-radius: 12px;
		background: var(--chip);
		font-size: 13px;
		font-weight: 600;
		text-align: center;
	}
	.pick.primary {
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.pick:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 2px;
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
		font-weight: 600;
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
		border-radius: 8px;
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
	/* Phone: the open bill is a sheet over the list, not a page that replaces it. The list keeps its
	   place, so closing the bill comes back to the same row (bug #31). */
	.page:not(.wide) .viewer {
		position: fixed;
		inset: 0;
		z-index: 40;
		overflow-y: auto;
		overscroll-behavior: contain;
		border-radius: 0;
		margin: 0;
		padding-bottom: calc(24px + env(safe-area-inset-bottom));
		background: var(--bg);
		animation: sheet-in 220ms cubic-bezier(0.23, 1, 0.32, 1);
	}
	@keyframes sheet-in {
		from {
			transform: translateY(24px);
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.page:not(.wide) .viewer {
			animation: none;
		}
	}
	.viewer {
		position: sticky;
		top: 12px;
	}
	/* The open bill scrolls in its own panel of a fixed height, one screen: a taller bill made the page
	   taller, and picking a shorter one shrank it, so the browser pulled the list up (bug #19/#25). */
	.page.wide .viewer {
		height: calc(100dvh - 24px);
		overflow-y: auto;
		overscroll-behavior: contain;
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
		border-radius: 8px;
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
		width: 36px;
		height: 36px;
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
		font-weight: 600;
	}
	.st {
		font-size: 11px;
		font-weight: 600;
		padding: 1px 8px;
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
	.billb { position: absolute; right: -4px; bottom: -4px; width: 16px; height: 20px; border-radius: 4px; object-fit: cover; box-shadow: 0 0 0 2px var(--surface, #111); background: #fff; }
	.thumb:global(.loaded) {
		opacity: 1;
		filter: none;
		transform: none;
	}
</style>
