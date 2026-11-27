<script lang="ts">
	import { rise } from '#lib/motion.ts';
	// The review run bar (TR2): how many rows are left, and the actions that
	// move on. A category pick in the open row also moves on.
	import { store } from '#lib/store.svelte.ts';
	import { press } from '#lib/motion.ts';
</script>

{#if store.reviewRun}
	<div class="bar" role="status" transition:rise={{ y: -8, duration: 260 }}>
		<span class="what"><b>Review run</b>. <span class="left">{store.reviewLeft}</span> left</span>
		<span class="acts">
			<button class="btn primary" use:press disabled={!store.openId} onclick={() => store.reviewNext(store.openId ?? undefined)}>{store.cashewTracks ? 'Next' : 'Mark reviewed'}</button>
			<button class="btn ghost" use:press onclick={() => store.skipReview()}>Skip</button>
			<button class="btn ghost" use:press onclick={() => store.stopReview()}>Stop</button>
		</span>
	</div>
{/if}

<style>
	.bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		flex-wrap: wrap;
		gap: 8px;
		padding: var(--s-2) var(--s-2) var(--s-2) var(--s-4);
		border-radius: var(--radius-card);
		box-shadow: inset 0 0 0 1px var(--line);
		background: var(--accent-container);
		color: var(--accent-text);
		font-size: 14px;
	}
	.acts {
		display: flex;
		gap: 6px;
	}
	.what b {
		font-weight: 800;
	}
	.left {
		font-family: var(--mono);
		font-weight: 700;
	}
	@media (max-width: 899px) {
		.acts {
			width: 100%;
		}
		.acts .btn:first-child {
			flex: 1;
		}
	}
</style>
