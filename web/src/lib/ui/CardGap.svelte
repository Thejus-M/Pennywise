<script lang="ts">
	// A card whose fetched rows do not add up to the bank site's figure (Model.cardGap): a "!" and, unless
	// compact, both figures, ours first. The tooltip says what may be missing.
	import Icon from '#lib/ui/Icon.svelte';
	let { gap, compact = false }: { gap: { show: boolean; text: string; tip: string }; compact?: boolean } = $props();
</script>

{#if gap?.show}
	<span class="gap" class:compact title={gap.tip} role="note" aria-label={gap.tip}>
		<Icon name="alert" size={14} />{#if !compact}<span class="t num">{gap.text}</span>{/if}
	</span>
{/if}

<style>
	.gap {
		display: inline-flex;
		align-items: flex-start;
		max-width: 100%;
		gap: 4px;
		color: var(--pending);
		font-size: 12px;
		cursor: help;
		min-width: 0;
	}
	.t {
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.compact {
		vertical-align: -2px;
		margin-right: 4px;
	}
</style>
