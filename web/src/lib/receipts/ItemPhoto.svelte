<script lang="ts">
	// A bill line's product photo, cropped from the bill's screenshot (txdb item-photos).
	// zoom: tap shows it at full size (not inside another button).
	let { receiptId, line, alt = '', zoom = true }: { receiptId: string; line: number; alt?: string; zoom?: boolean } = $props();
	const src = $derived(`/api/receipts/${encodeURIComponent(receiptId)}/items/${line}/photo`);
	let dlg = $state<HTMLDialogElement>();
	let broken = $state(false);
</script>

{#if !broken}
	<!-- a tap shows the photo large; it works inside a row button too (the row's own click does not fire) -->
	<span
		class="ph"
		class:zoomable={zoom}
		role="button"
		tabindex="0"
		aria-label="Show the photo of {alt} large"
		onclick={(e) => { e.preventDefault(); e.stopPropagation(); dlg?.showModal(); }}
		onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); e.stopPropagation(); dlg?.showModal(); } }}
	><img {src} {alt} loading="lazy" onerror={() => (broken = true)} /></span>
	<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
	<dialog bind:this={dlg} onclick={(e) => { e.preventDefault(); e.stopPropagation(); dlg?.close(); }}><img {src} {alt} /><span class="cap">{alt}</span></dialog>
{/if}

<style>
	.ph { display: inline-grid; place-items: center; flex: none; width: 36px; height: 36px; margin-right: 8px; padding: 0; border: 0; border-radius: 8px; overflow: hidden; background: #fff; vertical-align: middle; cursor: inherit; }
	.ph { cursor: zoom-in; }
	.ph img { width: 100%; height: 100%; object-fit: contain; }
	dialog { padding: 12px; border: 0; border-radius: 16px; background: #fff; cursor: zoom-out; }
	dialog::backdrop { background: rgb(0 0 0 / .6); }
	dialog img { display: block; width: min(88vw, 560px); max-height: 78vh; object-fit: contain; image-rendering: auto; }
	.cap { display: block; max-width: min(88vw, 560px); margin-top: 8px; color: #222; font-size: 13px; text-align: center; }
</style>
