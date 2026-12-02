<script lang="ts">
	// A bill line's product photo, cropped from the bill's screenshot (txdb item-photos).
	// zoom: tap shows it at full size (not inside another button).
	let { receiptId, line, alt = '', zoom = false }: { receiptId: string; line: number; alt?: string; zoom?: boolean } = $props();
	const src = $derived(`/api/receipts/${encodeURIComponent(receiptId)}/items/${line}/photo`);
	let dlg = $state<HTMLDialogElement>();
	let broken = $state(false);
</script>

{#if !broken}
	{#if zoom}
		<button type="button" class="ph" aria-label="Photo of {alt}" onclick={() => dlg?.showModal()}><img {src} {alt} loading="lazy" onerror={() => (broken = true)} /></button>
		<dialog bind:this={dlg} onclick={() => dlg?.close()}><img {src} {alt} /></dialog>
	{:else}
		<span class="ph"><img {src} {alt} loading="lazy" onerror={() => (broken = true)} /></span>
	{/if}
{/if}

<style>
	.ph { display: inline-grid; place-items: center; flex: none; width: 36px; height: 36px; margin-right: 8px; padding: 0; border: 0; border-radius: 8px; overflow: hidden; background: #fff; vertical-align: middle; cursor: inherit; }
	button.ph { cursor: zoom-in; }
	.ph img { width: 100%; height: 100%; object-fit: contain; }
	dialog { padding: 12px; border: 0; border-radius: 16px; background: #fff; cursor: zoom-out; }
	dialog::backdrop { background: rgb(0 0 0 / .6); }
	dialog img { display: block; max-width: min(90vw, 640px); max-height: 80vh; image-rendering: auto; }
</style>
