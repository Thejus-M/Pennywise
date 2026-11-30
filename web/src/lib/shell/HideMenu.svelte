<script lang="ts">
	// The eye in the rail: a click opens a small menu to show every amount, hide only the bank
	// balances, or hide every amount (prefs hide modes). H still turns the last mode on and off.
	// The menu sits beside the eye, fixed to the window, so the rail never clips it.
	import { press } from '#lib/motion.ts';
	import { portal } from '#lib/portal.ts';
	import { hideMode, setHideMode, type HideMode } from '#lib/prefs.ts';

	let mode = $state<HideMode>(hideMode());
	$effect(() => {
		// H and the command palette change it elsewhere: follow the root attribute.
		const mo = new MutationObserver(() => (mode = hideMode()));
		mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-hide'] });
		return () => mo.disconnect();
	});

	let open = $state(false);
	let btn = $state<HTMLButtonElement>();
	let menu = $state<HTMLDivElement>();
	let pos = $state('');
	const OPTIONS: [HideMode, string, string][] = [
		['', 'Show all amounts', 'Every figure readable'],
		['bal', 'Hide bank balances', 'Spending stays readable'],
		['all', 'Hide all amounts', 'Every money figure blurred']
	];
	function toggle() {
		open = !open;
		if (!open || !btn) return;
		const r = btn.getBoundingClientRect();
		pos = `left:${r.right + 8}px;bottom:${Math.max(8, window.innerHeight - r.bottom)}px`;
	}
	function pick(m: HideMode) {
		setHideMode(m);
		mode = m;
		open = false;
		btn?.focus();
	}
	$effect(() => {
		if (!open) return;
		(menu?.querySelector('[aria-checked="true"]') as HTMLElement | null)?.focus();
		const away = (e: Event) => { if (!menu?.contains(e.target as Node) && !btn?.contains(e.target as Node)) open = false; };
		const key = (e: KeyboardEvent) => {
			if (e.key === 'Escape') { open = false; btn?.focus(); }
			if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
				e.preventDefault();
				const items = [...(menu?.querySelectorAll<HTMLElement>('[role="menuitemradio"]') ?? [])];
				const i = items.indexOf(document.activeElement as HTMLElement);
				items[(i + (e.key === 'ArrowDown' ? 1 : items.length - 1)) % items.length]?.focus();
			}
		};
		window.addEventListener('pointerdown', away);
		window.addEventListener('keydown', key);
		return () => { window.removeEventListener('pointerdown', away); window.removeEventListener('keydown', key); };
	});
	const title = $derived(mode === 'all' ? 'All amounts hidden (H)' : mode === 'bal' ? 'Bank balances hidden (H)' : 'Hide amounts (H)');
</script>

<button bind:this={btn} class="eye" class:part={mode === 'bal'} {title} aria-label={title} aria-haspopup="menu" aria-expanded={open} aria-pressed={mode !== ''} use:press onclick={toggle}>
	<svg viewBox="0 0 24 24" aria-hidden="true"><path d={mode ? 'M3 3l18 18M10.6 10.6a2 2 0 0 0 2.8 2.8M9.4 5.2A9.7 9.7 0 0 1 12 5c5 0 9 5 9 7a12 12 0 0 1-2.6 3.4M6.1 6.1C3.9 7.6 3 10.4 3 12c0 2 4 7 9 7a9.5 9.5 0 0 0 4.3-1' : 'M3 12s3.5-7 9-7 9 7 9 7-3.5 7-9 7-9-7-9-7z M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z'} /></svg>
	{#if mode === 'bal'}<span class="dot" aria-hidden="true"></span>{/if}
</button>
{#if open}
	<div bind:this={menu} class="hm" role="menu" aria-label="Hide amounts" style={pos} use:portal>
		{#each OPTIONS as [m, label, hint] (m)}
			<button role="menuitemradio" aria-checked={mode === m} class:on={mode === m} onclick={() => pick(m)}>
				<span class="ck" aria-hidden="true">{mode === m ? '✓' : ''}</span>
				<span class="t"><b>{label}</b><span>{hint}</span></span>
			</button>
		{/each}
		<p class="kh">Press <kbd>H</kbd> to switch it on and off</p>
	</div>
{/if}

<style>
	.eye {
		position: relative;
		width: 44px;
		height: 36px;
		border-radius: 12px;
		display: grid;
		place-items: center;
		color: var(--dim-2);
		background: none;
		border: 0;
		margin-top: auto;
	}
	.eye:hover,
	.eye[aria-expanded='true'] {
		background: var(--fill-hover);
	}
	.eye[aria-pressed='true'] {
		color: var(--accent-text);
	}
	.eye svg {
		width: 20px;
		height: 20px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.dot {
		position: absolute;
		right: 9px;
		top: 6px;
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: var(--accent);
		box-shadow: 0 0 0 2px var(--rail, var(--bg));
	}
	.hm {
		position: fixed;
		z-index: 80;
		display: grid;
		gap: 2px;
		width: 248px;
		padding: 6px;
		border-radius: 16px;
		background: var(--raised);
		color: var(--fg);
		box-shadow: 0 12px 32px rgb(0 0 0 / 0.4), 0 0 0 1px var(--sep);
		animation: hm-in 140ms var(--ease-out);
	}
	.hm button {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		width: 100%;
		padding: 8px 10px;
		border: 0;
		border-radius: 10px;
		background: none;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
	.hm button:hover,
	.hm button:focus-visible {
		background: var(--fill-hover);
		outline: none;
	}
	.hm button.on b {
		color: var(--accent-text);
	}
	.ck {
		width: 14px;
		flex: none;
		color: var(--accent-text);
		font-weight: 700;
		font-size: 13px;
	}
	.t {
		display: grid;
		gap: 1px;
	}
	.t b {
		font-size: 13px;
		font-weight: 700;
	}
	.t span {
		font-size: 11px;
		color: var(--dim-2);
	}
	.kh {
		margin: 4px 10px 4px 32px;
		font-size: 11px;
		color: var(--dim-3);
	}
	kbd {
		padding: 0 4px;
		border-radius: 4px;
		background: var(--chip);
		font-family: var(--mono);
		font-size: 10px;
	}
	@keyframes hm-in {
		from {
			opacity: 0;
			transform: translateX(-4px);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.hm {
			animation: none;
		}
	}
</style>
