<script lang="ts">
	// Photos uploaded but not read yet. Not listed on the page (a long list pushed the bills down):
	// one button "N photos to read" opens a grid of them in a dialog. A photo opens large (← / →);
	// Remove drops a photo that is not a bill or is cut off; Read all starts the reader on every photo.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { api } from '#lib/api.ts';
	import { store } from '#lib/store.svelte.ts';
	import Icon from '#lib/ui/Icon.svelte';

	let photos = $state<any[]>([]);
	let busy = $state(false);
	let dlg = $state<HTMLDialogElement>();
	let view = $state<number | null>(null); // index of the photo shown large, null = the grid

	async function load() {
		try {
			const r = await api.get<any>('/receipts/pending');
			photos = r.photos ?? [];
			if (r.scanning) store.scanning = true;
		} catch {
			photos = [];
		}
	}
	$effect(() => {
		void store.scanning; // reload when a scan ends
		load();
	});
	const src = (p: any) => `/api/receipts/pending/image?name=${encodeURIComponent(p.name)}`;
	const readable = $derived(photos.filter((p) => !p.problem).length);
	const mb = (n: number) => (n / 1048576).toFixed(1) + ' MB';

	function openGrid() {
		view = null;
		dlg?.showModal();
	}
	async function readAll() {
		busy = true;
		try {
			await api.post('/receipts/scan', {});
			store.scanning = true;
			dlg?.close();
		} catch (e) {
			store.toast(`Could not start: ${(e as Error).message}`, 'debit');
		}
		busy = false;
	}
	async function remove(name: string) {
		try {
			await api.post('/receipts/pending/remove', { name });
			const i = photos.findIndex((p) => p.name === name);
			photos = photos.filter((p) => p.name !== name);
			if (view !== null) view = photos.length ? Math.min(i, photos.length - 1) : null;
			if (!photos.length) dlg?.close();
		} catch (e) {
			store.toast(`Could not remove: ${(e as Error).message}`, 'debit');
		}
	}
	const step = (d: number) => {
		if (view !== null && photos.length) view = (view + d + photos.length) % photos.length;
	};
	function keys(e: KeyboardEvent) {
		if (view === null) return;
		if (e.key === 'ArrowRight') step(1);
		else if (e.key === 'ArrowLeft') step(-1);
		else if (e.key === 'Escape') view = null; // Esc goes back to the grid first, then closes
		else return;
		e.preventDefault();
	}
</script>

{#if photos.length}
	<!-- an icon with the count, in the page header beside the other actions -->
	<button class="icon-btn waiting" class:busy={store.scanning} onclick={openGrid} aria-haspopup="dialog"
		aria-label={store.scanning ? `Reading ${photos.length} photos` : `${photos.length} ${photos.length === 1 ? 'photo' : 'photos'} to read`}
		title={store.scanning ? `Reading ${photos.length} photos…` : `${photos.length} ${photos.length === 1 ? 'photo' : 'photos'} to read`}>
		<Icon name="photos" size={20} />
		<span class="badge num">{photos.length > 99 ? '99+' : photos.length}</span>
	</button>
{/if}

<dialog bind:this={dlg} class="photos" aria-label="Photos to read" onkeydown={keys} onclose={() => (view = null)}>
	<header>
		<!-- one line at any width: the count, then icon actions (bug #33) -->
		<h2 class="num">{view === null ? `${photos.length} to read` : `${view + 1} / ${photos.length}`}</h2>
		<span class="acts">
			{#if view !== null}<button class="icon-btn" onclick={() => (view = null)} aria-label="All photos" title="All photos"><Icon name="photos" size={20} /></button>{/if}
			{#if store.scanning}<span class="reading">Reading…</span>
			{:else if readable}<button class="btn primary" disabled={busy} onclick={readAll} title="Read all {readable} photos">Read all</button>{/if}
			<button class="icon-btn" onclick={() => dlg?.close()} aria-label="Close" title="Close"><Icon name="close" size={20} /></button>
		</span>
	</header>
	{#if view === null}
		<ul class="grid">
			{#each photos as p, i (p.name)}
				<li>
					<button class="tile" onclick={() => (view = i)} title={p.name}>
						<img src={src(p)} alt="" loading="lazy" />
						<span class="cap" class:bad={!!p.problem}>{p.problem || mb(p.size)}</span>
					</button>
				</li>
			{/each}
		</ul>
	{:else if photos[view]}
		{@const p = photos[view]}
		<div class="large">
			<button class="nav" onclick={() => step(-1)} aria-label="Previous photo">‹</button>
			<img src={src(p)} alt={p.name} />
			<button class="nav" onclick={() => step(1)} aria-label="Next photo">›</button>
		</div>
		<footer>
			<span class="nm">{p.name}<span class="sub" class:bad={!!p.problem}>{p.problem || mb(p.size) + ' · not read yet'}</span></span>
			<button class="btn bad" onclick={() => remove(p.name)} title="Not a bill, or cut off: delete this photo">Remove</button>
		</footer>
	{/if}
</dialog>

<style>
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
	.btn.bad,
	.bad {
		color: var(--debit);
	}
	.icon-btn {
		position: relative;
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		border-radius: 12px;
		background: var(--chip);
	}
	.icon-btn:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 2px;
	}
	.badge {
		position: absolute;
		top: -5px;
		right: -5px;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		border-radius: 999px;
		display: grid;
		place-items: center;
		font-size: 11px;
		font-weight: 700;
		line-height: 1;
		background: var(--accent-container);
		color: var(--accent-text);
	}
	.waiting.busy .badge {
		animation: pulse 1.2s ease-in-out infinite;
	}
	@keyframes pulse {
		50% {
			opacity: 0.5;
		}
	}
	dialog.photos {
		width: min(100vw - 24px, 1100px);
		height: min(100dvh - 24px, 900px);
		max-width: none;
		max-height: none;
		padding: 0;
		border: none;
		border-radius: 16px;
		background: var(--surface);
		color: inherit;
		grid-template-rows: auto 1fr auto;
	}
	dialog.photos[open] {
		display: grid;
		animation: rise 200ms cubic-bezier(0.23, 1, 0.32, 1);
	}
	dialog.photos::backdrop {
		background: rgb(0 0 0 / 0.6);
	}
	@keyframes rise {
		from {
			opacity: 0;
			transform: translateY(8px) scale(0.98);
		}
	}
	header,
	footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
	}
	h2 {
		margin: 0;
		font-size: 16px;
		white-space: nowrap;
	}
	.acts {
		display: flex;
		gap: 8px;
		align-items: center;
	}
	.reading,
	.cap,
	.sub {
		color: var(--dim-2);
	}
	.reading {
		font-size: 14px;
	}
	.grid {
		list-style: none;
		margin: 0;
		padding: 4px 16px 16px;
		overflow: auto;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 10px;
		align-content: start;
		min-height: 0;
	}
	.tile {
		display: grid;
		width: 100%;
		border-radius: 10px;
		overflow: hidden;
		background: var(--chip);
		text-align: left;
	}
	.tile img {
		width: 100%;
		aspect-ratio: 3 / 4;
		object-fit: cover;
		display: block;
	}
	.tile:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 2px;
	}
	.cap {
		padding: 6px 8px;
		font-size: 12px;
	}
	.large {
		display: grid;
		grid-template-columns: 48px 1fr 48px;
		align-items: center;
		min-height: 0;
		padding: 0 8px;
	}
	.large img {
		max-width: 100%;
		max-height: 100%;
		object-fit: contain;
		justify-self: center;
		min-height: 0;
	}
	.nav {
		font-size: 32px;
		height: 64px;
		border-radius: 12px;
	}
	.nav:hover {
		background: var(--chip);
	}
	.nm {
		display: grid;
		font-size: 14px;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.sub {
		font-size: 12px;
	}
	@media (prefers-reduced-motion: reduce) {
		dialog.photos[open] {
			animation: none;
		}
	}
</style>
