<script lang="ts">
	/* eslint-disable @typescript-eslint/no-explicit-any */
	// The bill's own photo (every page of a clubbed bill), folded under the product photos. Closed by default;
	// the open state is kept for this browser (a convenience only).
	let { receipt }: { receipt: any } = $props();
	const KEY = 'pw:origBill';
	let open = $state(false);
	try {
		open = localStorage.getItem(KEY) === '1';
	} catch {
		/* no storage: stays closed */
	}
	function toggle() {
		open = !open;
		try {
			localStorage.setItem(KEY, open ? '1' : '0');
		} catch {
			/* ignore */
		}
	}
	const has = $derived(!!(receipt && (receipt.storedPath || receipt.thumbPath || receipt.imageSaved)));
	const ids = $derived(receipt ? [receipt.id, ...((receipt.pages ?? []).map((p: any) => p.id) as string[])] : []);
</script>

{#if has}
	<div class="ob">
		<button type="button" class="tg" aria-expanded={open} onclick={toggle}>
			<svg class:on={open} viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
			<img class="mini" src="/api/receipts/{receipt.id}/image?thumb=1" alt="" loading="lazy" />
			<span>Original bill{ids.length > 1 ? ` · ${ids.length} pages` : ''}</span>
		</button>
		{#if open}
			<div class="imgs">
				{#each ids as id (id)}<a href="/api/receipts/{id}/image" target="_blank" rel="noopener"><img src="/api/receipts/{id}/image" alt="The bill" loading="lazy" /></a>{/each}
			</div>
		{/if}
	</div>
{/if}

<style>
	.ob { margin-top: 10px; }
	.tg { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 36px; padding: 4px 6px; border: 0; border-radius: 10px; background: none; color: var(--dim-2); font: inherit; font-size: 12px; text-align: left; cursor: pointer; }
	.tg:hover { background: color-mix(in srgb, var(--fg) 6%, transparent); }
	.tg svg { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 2; transition: transform 150ms; }
	.tg svg.on { transform: rotate(90deg); }
	.mini { width: 22px; height: 28px; border-radius: 4px; object-fit: cover; background: var(--chip); }
	.imgs { display: grid; gap: 8px; margin-top: 6px; }
	.imgs img { display: block; width: 100%; max-height: 80vh; object-fit: contain; border-radius: 12px; background: #fff; }
</style>
