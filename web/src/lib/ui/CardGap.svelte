<script lang="ts">
	// A card whose fetched rows do not add up to the bank site's figure (Model.cardGap): a "!" and, unless
	// compact, both figures, ours first. The tooltip says what may be missing.
	import Icon from '#lib/ui/Icon.svelte';
	let { gap, compact = false }: { gap: { show: boolean; text: string; tip: string }; compact?: boolean } = $props();
</script>

{#if gap?.show}
	<span class="gap" class:compact title={gap.tip} role="note" aria-label={gap.tip}>
		<Icon name="alert" size={14} />{#if !compact}{@const [rows, site] = gap.text.split(' · ')}<span class="t num"><span>{rows}</span>{#if site}<span>{site}</span>{/if}</span>{/if}
	</span>
{/if}

<style>
	/* icon in its own column; each figure on its own line, so a line never breaks inside a figure */
	.gap {
		display: inline-grid;
		grid-template-columns: 14px minmax(0, 1fr);
		align-items: start;
		max-width: 100%;
		gap: 4px;
		color: var(--pending);
		font-size: 12px;
		cursor: help;
		min-width: 0;
	}
	.gap :global(svg) {
		margin-top: 1px;
	}
	.t {
		display: grid;
		min-width: 0;
	}
	.t > span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	/* wide enough: both figures on one line */
	@media (min-width: 900px) {
		.t {
			display: flex;
			gap: 8px;
		}
		.t > span + span::before {
			content: '· ';
		}
	}
	.compact {
		display: inline-flex;
		vertical-align: -2px;
		margin-right: 4px;
	}
</style>
