<script lang="ts">
	// Receipts (shop bills): add a photo, see what was read, and link each
	// one to the payment it was for. Big screens: list | viewer.
	import { onMount } from 'svelte';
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

	type Tab = 'unmatched' | 'linked' | 'cash' | 'ignored' | 'all';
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
		['ignored', 'Not bills'],
		['all', 'All']
	];
	const count = (t: Tab) => (t === 'all' ? store.receipts.length : store.receipts.filter((r: any) => r.state === t).length);
	const list = $derived(tab === 'all' ? store.receipts : store.receipts.filter((r: any) => r.state === tab));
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
	const txnName = (r: any) => {
		const t = r.transactionId ? store.transactions.find((x: any) => x.id === r.transactionId) : null;
		return t ? M.transactionDisplayName(t, store.merchantNames) : '';
	};
</script>

<svelte:head><title>Receipts · pennywise</title></svelte:head>

<main class="pw-page rc" class:wide={store.wide}>
	{#if !store.wide}<Header back />{/if}
	<header class="pw-head">
		<div class="ttl">
			<span class="eyebrow">{store.toLink > 0 ? `${store.toLink} to link` : `${store.receipts.length} ${store.receipts.length === 1 ? 'bill' : 'bills'}`}</span>
			<h1 class="pw-title">Receipts</h1>
			<p class="lead">Photos of shop bills. Link each one to the payment it was for.</p>
		</div>
		<div class="add">
			<input bind:this={fileEl} type="file" accept="image/*" multiple hidden onchange={add} />
			<button class="btn primary" use:press onclick={() => fileEl?.click()}>Add receipt</button>
		</div>
	</header>

	<WaitingPhotos />
	{#if store.scanning || (scanLines.length && !machineHidden)}
		<BillMachine lines={scanLines} scanning={store.scanning} onclose={() => (machineHidden = true)} />
	{:else if reader && !reader.reader}
		<p class="note">Photos are saved, but the receipt reader is not set up on this PC, so nothing is read yet. You can still link a receipt by hand.</p>
	{/if}

	<nav class="tabs" aria-label="Receipt groups">
		{#each tabs as [t, label] (t)}
			<button class:on={tab === t} aria-pressed={tab === t} use:press onclick={() => { tabSettled = true; tab = t; }}>{label} <span class="n">{count(t)}</span></button>
		{/each}
	</nav>

	<div class="split" class:open={!!sel}>
		<section class="card list" aria-label="Receipts">
			{#if list.length === 0}
				<div class="empty">
					<p class="e1">{tab === 'unmatched' ? 'Every receipt is linked' : store.receipts.length === 0 ? 'No receipts yet' : 'No receipts in this group'}</p>
					<p class="e2">{store.receipts.length === 0 ? 'Add a photo of a shop bill to start.' : 'Pick another group above.'}</p>
				</div>
			{:else}
				<ul>
					{#each list as r (r.id)}
						<li>
							<button class:current={sel?.id === r.id} onclick={() => open(r.id)}>
								{#if r.thumbPath || r.storedPath}
									<img class="thumb" src="/api/receipts/{r.id}/image?thumb=1" alt="" loading="lazy" onload={(e) => (e.currentTarget as HTMLImageElement).classList.add("loaded")} />
								{:else}
									<CatAvatar category={r.category?.category} amount={-1} size={40} />
								{/if}
								<span class="info">
									<span class="name">{r.merchant || txnName(r) || 'Receipt'}</span>
									<span class="sub">{r.date ? M.formatDate(r.date) : 'No date'}{r.state === 'linked' && txnName(r) ? ' · ' + txnName(r) : ''}{r.needsReview ? ' · check' : ''}</span>
								</span>
								<span class="right">
									<span class="num">{r2(r.total)}</span>
									<span class="pw-tag" class:accent={r.state === 'unmatched'} class:credit={r.state === 'linked'}>{({ unmatched: 'to link', linked: 'linked', cash: 'cash', ignored: 'not a bill' } as Record<string, string>)[r.state] ?? r.state}</span>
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
	.rc {
		width: 100%;
		max-width: 560px;
	}
	.rc.wide {
		max-width: var(--page-max);
	}
	.ttl {
		display: grid;
		gap: var(--s-1);
		min-width: 0;
	}
	.lead {
		margin: var(--s-1) 0 0;
		font-size: var(--t-sm);
		color: var(--dim-2);
	}
	.note {
		margin: 0;
		padding: var(--s-3) var(--s-4);
		border-radius: var(--radius);
		background: var(--surface);
		font-size: var(--t-sm);
		color: var(--dim-2);
	}
	.tabs {
		display: flex;
		gap: var(--s-1);
		flex-wrap: wrap;
	}
	.tabs button {
		display: inline-flex;
		align-items: center;
		gap: var(--s-2);
		min-height: var(--ctl-h);
		padding: 0 var(--s-4);
		border-radius: var(--radius-pill);
		font-size: var(--t-sm);
		font-weight: 700;
		color: var(--dim-1);
		background: transparent;
		transition: background-color var(--t-fast) var(--ease-out), color var(--t-fast) var(--ease-out);
	}
	@media (hover: hover) {
		.tabs button:not(.on):hover {
			background: var(--fill-hover);
			color: var(--fg);
		}
	}
	.tabs button.on {
		background: var(--accent);
		color: var(--on-accent);
	}
	/* Phone: one row that scrolls sideways, 44 px targets (QA R1-18, R1-9). */
	.rc:not(.wide) .tabs {
		flex-wrap: nowrap;
		overflow-x: auto;
		scrollbar-width: none;
		margin: 0 calc(-1 * var(--page-pad));
		padding: 0 var(--page-pad);
	}
	.rc:not(.wide) .tabs button {
		flex: none;
		min-height: 44px;
	}
	.n {
		font-family: var(--mono);
		font-size: var(--t-xs);
		opacity: 0.8;
	}
	.split {
		display: grid;
		gap: var(--s-4);
		align-items: start;
	}
	.rc.wide .split {
		grid-template-columns: minmax(0, 400px) minmax(0, 1fr);
	}
	.rc:not(.wide) .split.open .list {
		display: none;
	}
	.list {
		padding: var(--s-2);
	}
	.viewer {
		position: sticky;
		top: var(--s-4);
		padding: var(--s-5) var(--s-6) var(--s-6);
	}
	.rc:not(.wide) .viewer {
		padding: var(--s-4);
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
		min-height: 56px;
		display: flex;
		align-items: center;
		gap: var(--s-3);
		padding: var(--s-2) var(--s-3);
		border-radius: var(--radius);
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
		border-radius: var(--radius-sm);
		object-fit: cover;
		flex: none;
		background: var(--sunken);
	}
	.info {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 2px;
	}
	.name {
		font-size: var(--t-md);
		font-weight: 650;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.sub {
		font-size: var(--t-xs);
		color: var(--dim-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.right {
		display: grid;
		justify-items: end;
		gap: var(--s-1);
		font-size: var(--t-sm);
		font-weight: 700;
	}
	.empty {
		padding: var(--s-8) var(--s-4);
		text-align: center;
	}
	.e1 {
		margin: 0;
		font-size: var(--t-md);
		font-weight: 750;
	}
	.e2 {
		margin: var(--s-1) 0 0;
		font-size: var(--t-sm);
		color: var(--dim-2);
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
	.thumb:global(.loaded) {
		opacity: 1;
		filter: none;
		transform: none;
	}
	@media (prefers-reduced-motion: reduce) {
		.thumb {
			filter: none;
			transform: none;
			transition: opacity var(--t-fast) linear;
		}
	}
</style>
