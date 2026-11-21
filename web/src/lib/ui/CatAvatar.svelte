<script lang="ts">
	// Cashew-style category circle: a tint of the category colour with the
	// glyph in the full colour. No category: a neutral circle with an arrow.
	import { store, M } from '#lib/store.svelte.ts';

	let {
		category = '',
		sub = '',
		amount = 0,
		transfer = false,
		size = 40
	}: { category?: string; sub?: string; amount?: number; transfer?: boolean; size?: number } = $props();

	const cat = $derived(category ? store.categories.find((c: any) => c.name === category) : null);
	const color = $derived(transfer ? 'var(--accent)' : cat?.color || (amount < 0 ? 'var(--debit)' : 'var(--credit)'));
	const icon = $derived(transfer ? '⇄' : cat ? M.categoryIcon(category, store.categories) : amount < 0 ? '↓' : '↑');
	const subIcon = $derived(cat && sub ? M.subcategoryIcon(category, sub, store.categories) : '');
</script>

<span
	class="av"
	class:plain={!cat && !transfer}
	style="--c: {color}; --s: {size}px"
	title={category ? `${category}${sub ? ' › ' + sub : ''}` : ''}
	aria-hidden="true"
>
	<span class="ico">{subIcon || icon}</span>
</span>

<style>
	.av {
		flex: none;
		width: var(--s);
		height: var(--s);
		border-radius: 50%;
		display: grid;
		place-items: center;
		background: color-mix(in srgb, var(--c) 24%, var(--surface));
		color: color-mix(in srgb, var(--c) 80%, var(--fg));
		font-size: calc(var(--s) * 0.45);
		line-height: 1;
	}
	.av.plain {
		background: var(--chip);
		color: var(--c);
	}
</style>
