<script lang="ts">
	// Photos uploaded but not read yet, with Read now (all waiting), and Remove for a cut-off upload.
	/* eslint-disable @typescript-eslint/no-explicit-any */
	import { api } from '#lib/api.ts';
	import { store } from '#lib/store.svelte.ts';
	import { slide } from 'svelte/transition';

	let photos = $state<any[]>([]);
	let busy = $state(false);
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
	async function readNow() {
		busy = true;
		try {
			await api.post('/receipts/scan', {});
			store.scanning = true;
		} catch (e) {
			store.toast(`Could not start: ${(e as Error).message}`, 'debit');
		}
		busy = false;
	}
	async function remove(name: string) {
		try {
			await api.post('/receipts/pending/remove', { name });
			photos = photos.filter((p) => p.name !== name);
		} catch (e) {
			store.toast(`Could not remove: ${(e as Error).message}`, 'debit');
		}
	}
	const mb = (n: number) => (n / 1048576).toFixed(1) + ' MB';
	const readable = $derived(photos.filter((p) => !p.problem).length);
</script>

{#if photos.length}
	<section class="card wait" aria-label="Photos waiting to be read">
		<div class="head">
			<h2>{photos.length} {photos.length === 1 ? 'photo' : 'photos'} waiting</h2>
			{#if store.scanning}<span class="pw-tag accent">Reading</span>
			{:else if readable}<button class="btn primary" disabled={busy} onclick={readNow}>Read now</button>{/if}
		</div>
		<ul>
			{#each photos as p (p.name)}
				<li out:slide={{ duration: 200 }}>
					<span class="nm">{p.name}<span class="sub" class:bad={!!p.problem}>{p.problem || mb(p.size) + ' · not read yet'}</span></span>
					{#if p.problem}<button class="link bad" onclick={() => remove(p.name)}>Remove</button>{/if}
				</li>
			{/each}
		</ul>
	</section>
{/if}

<style>
	.wait { padding: var(--s-4) var(--s-5) var(--s-4); }
	.head { display: flex; justify-content: space-between; align-items: center; gap: 12px; min-height: 32px; }
	h2 { margin: 0; font-size: var(--t-md); font-weight: 750; color: var(--fg); }
	ul { list-style: none; margin: 6px 0 0; padding: 0; }
	li { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 10px; min-height: 44px; border-top: 1px solid var(--sep); }
	.nm { display: grid; min-width: 0; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
	.sub { color: var(--dim-2); font-size: 12px; white-space: normal; }
	.sub.bad, .link.bad { color: var(--debit); }
	.link { min-height: 44px; padding: 0 var(--s-2) !important; border-radius: var(--radius-pill); border: 0; background: none; padding: 0; font: inherit; font-size: 12px; font-weight: 700; cursor: pointer; }
</style>
