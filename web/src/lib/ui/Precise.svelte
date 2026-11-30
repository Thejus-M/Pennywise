<script lang="ts" module>
	import { M } from '#lib/store.svelte.ts';
	/** ₹1,23,456.70: always two places, the way the bank shows it. */
	export function exactRupees(n: number): string {
		let t = M.formatGrouped(Math.round((Number(n) || 0) * 100) / 100);
		if (!t.includes('.')) t += '.00';
		else if (/\.\d$/.test(t)) t += '0';
		return (n < 0 ? '-' : '') + '₹' + t.replace(/^-/, '');
	}
	/** One line per account: ••1234   ₹1,23,456.70   as of 30-Nov. */
	export function exactBalances(list: any[]): string {
		return list.map((b) => [(b.last4 ? '••' + b.last4 : ''), exactRupees(b.balance), b.asOf ? 'as of ' + M.formatDate(String(b.asOf).slice(0, 10)) : ''].filter(Boolean).join('   ')).join('\n');
	}
</script>

<script lang="ts">
	// A rounded amount that shows its exact figure above it: on hover, and kept open by a click
	// (a second click, Esc or a click anywhere else closes it). `exact` may hold several lines.
	// Inside a button (`clickable` false) the button's own click handler toggles `pinned` instead.
	import type { Snippet } from 'svelte';
	import { portal } from '#lib/portal.ts';

	let { exact, children, clickable = true, pinned = $bindable(false) }: { exact: string; children: Snippet; clickable?: boolean; pinned?: boolean } = $props();

	let el = $state<HTMLSpanElement>();
	let hover = $state(false);
	let pos = $state('');
	let tip = $state<HTMLSpanElement>();
	const open = $derived((hover || pinned) && exact !== '');
	// Fixed to the window, above the amount, so no scrolling or clipped parent can hide it.
	function place() {
		if (!el) return;
		const r = el.getBoundingClientRect();
		// kept inside the window by the tip's own width (8 px from each edge)
		const half = (tip?.offsetWidth ?? 180) / 2 + 8;
		const x = Math.min(Math.max(r.left + r.width / 2, half), window.innerWidth - half);
		pos = `left:${x}px;top:${r.top - 6}px`;
	}
	$effect(() => {
		if (!open) return;
		void tip; // placed again once the tip is drawn and its width is known
		place();
		const away = (e: Event) => { if (!el?.contains(e.target as Node)) pinned = false; };
		const esc = (e: KeyboardEvent) => { if (e.key === 'Escape') pinned = false; };
		const moved = () => place();
		window.addEventListener('pointerdown', away);
		window.addEventListener('keydown', esc);
		window.addEventListener('scroll', moved, true);
		window.addEventListener('resize', moved);
		return () => {
			window.removeEventListener('pointerdown', away);
			window.removeEventListener('keydown', esc);
			window.removeEventListener('scroll', moved, true);
			window.removeEventListener('resize', moved);
		};
	});
	function toggle(e: Event) {
		e.stopPropagation();
		pinned = !pinned;
	}
</script>

{#if clickable}
	<span bind:this={el} class="pr" class:pinned role="button" tabindex="0" aria-label="Exact amount: {exact}"
		onmouseenter={() => (hover = true)} onmouseleave={() => (hover = false)} onclick={toggle}
		onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggle(e); } }}>{@render children()}</span>
{:else}
	<span bind:this={el} class="pr" class:pinned role="presentation" onmouseenter={() => (hover = true)} onmouseleave={() => (hover = false)}>{@render children()}</span>
{/if}
{#if open}<span class="tip bal-tip" bind:this={tip} role="tooltip" style={pos} use:portal>{exact}</span>{/if}

<style>
	.pr { cursor: pointer; border-radius: 4px; text-decoration: underline dotted transparent; text-underline-offset: 3px; transition: text-decoration-color 120ms; }
	.pr:hover, .pr.pinned { text-decoration-color: currentColor; }
	.pr:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
	.tip {
		position: fixed;
		z-index: 80;
		transform: translate(-50%, -100%);
		padding: 6px 10px;
		border-radius: 10px;
		background: var(--raised);
		color: var(--fg);
		box-shadow: 0 6px 20px rgb(0 0 0 / 0.4), 0 0 0 1px var(--sep);
		font-family: var(--mono);
		font-size: 12px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		line-height: 1.5;
		white-space: pre;
		max-width: calc(100vw - 16px);
		overflow: hidden;
		text-overflow: ellipsis;
		pointer-events: none;
		animation: tip-in 120ms var(--ease-out);
	}
	@keyframes tip-in { from { opacity: 0; transform: translate(-50%, calc(-100% + 4px)); } }
	@media (prefers-reduced-motion: reduce) { .tip { animation: none; } }
</style>
