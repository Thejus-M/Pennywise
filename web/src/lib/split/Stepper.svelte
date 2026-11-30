<script lang="ts">
	// A number field for the splitter: − and + buttons (hold to repeat), ArrowUp / ArrowDown (Shift ×10,
	// Alt ×0.1), PageUp / PageDown (×10) and the wheel while it has focus. Typing still works; a typed
	// number is applied on Enter or when the field is left. Enter also moves to the next stepper.
	// `locked`: the value was set by hand (the others follow it); the lock button lets it follow again.
	import { onDestroy } from 'svelte';

	let {
		value,
		step = 1,
		min = 0,
		max = Infinity,
		unit = '',
		prefix = '',
		label,
		locked = false,
		onchange,
		onunlock
	}: {
		value: number;
		step?: number;
		min?: number;
		max?: number;
		unit?: string;
		prefix?: string;
		label: string;
		locked?: boolean;
		onchange: (v: number) => void;
		onunlock?: () => void;
	} = $props();

	let input: HTMLInputElement;
	let text = $state('');
	let editing = $state(false);
	const fmt = (n: number) => String(Math.round((Number(n) || 0) * 100) / 100);
	const shown = $derived(editing ? text : fmt(value));
	const clamp = (n: number) => Math.min(max, Math.max(min, Math.round(n * 100) / 100));

	/** One step up or down, to the next whole step (33.33 + 1 = 34, not 34.33). */
	function bump(dir: 1 | -1, k = 1) {
		const s = step * k;
		const v = Number(value) || 0;
		const next = dir > 0 ? Math.floor(v / s + 1e-9) * s + s : Math.ceil(v / s - 1e-9) * s - s;
		editing = false;
		const c = clamp(next);
		if (c !== clamp(v)) onchange(c);
	}
	function commit() {
		if (!editing) return;
		editing = false;
		const n = parseFloat(text.replace(/[₹,%×\s]/g, ''));
		if (Number.isFinite(n) && clamp(n) !== clamp(Number(value) || 0)) onchange(clamp(n));
	}
	function key(e: KeyboardEvent) {
		const k = e.shiftKey ? 10 : e.altKey ? 0.1 : 1;
		if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
			e.preventDefault();
			commit();
			bump(e.key === 'ArrowUp' ? 1 : -1, k);
		} else if (e.key === 'PageUp' || e.key === 'PageDown') {
			e.preventDefault();
			commit();
			bump(e.key === 'PageUp' ? 1 : -1, 10);
		} else if (e.key === 'Enter') {
			e.preventDefault();
			commit();
			const all = [...document.querySelectorAll<HTMLInputElement>('input.stp-in')];
			const next = all[all.indexOf(input) + 1];
			if (next) next.focus();
			else input.blur();
		} else if (e.key === 'Escape' && editing) {
			e.stopPropagation();
			editing = false;
		}
	}
	// The wheel steps only while the field has focus, so scrolling the list never changes a value.
	$effect(() => {
		const wheel = (e: WheelEvent) => {
			if (document.activeElement !== input || !e.deltaY) return;
			e.preventDefault();
			commit();
			bump(e.deltaY < 0 ? 1 : -1, e.shiftKey ? 10 : 1);
		};
		input.addEventListener('wheel', wheel, { passive: false });
		return () => input.removeEventListener('wheel', wheel);
	});

	// Hold − or +: one step now, then repeat after 400 ms every 80 ms.
	let wait: ReturnType<typeof setTimeout> | undefined;
	let rep: ReturnType<typeof setInterval> | undefined;
	function stop() {
		clearTimeout(wait);
		clearInterval(rep);
		wait = rep = undefined;
	}
	function hold(e: PointerEvent, dir: 1 | -1) {
		if (e.button !== 0) return;
		e.preventDefault();
		commit();
		bump(dir);
		stop();
		wait = setTimeout(() => (rep = setInterval(() => bump(dir), 80)), 400);
	}
	onDestroy(stop);
</script>

<span class="stp" class:locked>
	<button type="button" class="sb" tabindex="-1" aria-label="Less" disabled={(Number(value) || 0) <= min}
		onpointerdown={(e) => hold(e, -1)} onpointerup={stop} onpointerleave={stop} onpointercancel={stop}
		onclick={(e) => { if (e.detail === 0) bump(-1); }}>
		<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 12h12" /></svg>
	</button>
	<span class="box">
		{#if prefix}<span class="u">{prefix}</span>{/if}
		<input bind:this={input} class="stp-in" inputmode="decimal" autocomplete="off" aria-label={label} value={shown}
			onfocus={() => input.select()} oninput={(e) => { editing = true; text = e.currentTarget.value; }}
			onblur={commit} onkeydown={key} onclick={(e) => e.preventDefault()} />
		{#if unit}<span class="u">{unit}</span>{/if}
	</span>
	<button type="button" class="sb" tabindex="-1" aria-label="More" disabled={(Number(value) || 0) >= max}
		onpointerdown={(e) => hold(e, 1)} onpointerup={stop} onpointerleave={stop} onpointercancel={stop}
		onclick={(e) => { if (e.detail === 0) bump(1); }}>
		<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 12h12M12 6v12" /></svg>
	</button>
	{#if onunlock}
		<!-- always takes its room, so a lock never moves the field -->
		<span class="lk-slot">
			{#if locked}
				<button type="button" class="lk" title="Set by hand. Click to let it follow the others." aria-label="Let {label} follow the others" onclick={(e) => { e.preventDefault(); onunlock(); }}>
					<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="6" y="11" width="12" height="9" rx="2" /><path d="M9 11V8a3 3 0 0 1 6 0v3" /></svg>
				</button>
			{/if}
		</span>
	{/if}
</span>

<style>
	.stp { display: inline-flex; align-items: center; gap: 2px; flex: none; }
	.box { display: inline-flex; align-items: center; gap: 2px; height: 32px; padding: 0 8px; border-radius: 10px; background: var(--surface); color: var(--dim-3); font-size: 12px; }
	.box:focus-within { box-shadow: 0 0 0 2px var(--focus); }
	.stp.locked .box { box-shadow: inset 0 0 0 1px var(--border-normal); }
	.stp.locked .box:focus-within { box-shadow: 0 0 0 2px var(--focus); }
	input { width: 52px; border: 0; background: none; color: var(--fg); font-family: var(--mono); font-size: 13px; font-weight: 700; text-align: right; font-variant-numeric: tabular-nums; }
	input:focus { outline: none; }
	.u { font-family: var(--mono); }
	.sb, .lk { display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border: 0; border-radius: 8px; background: none; color: var(--dim-2); cursor: pointer; touch-action: manipulation; user-select: none; }
	.sb:hover:not(:disabled), .lk:hover { background: var(--fill-hover); color: var(--fg); }
	.sb:disabled { opacity: .3; cursor: default; }
	.sb svg, .lk svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
	.lk-slot { display: inline-grid; width: 22px; flex: none; }
	.lk { width: 22px; color: var(--accent); }
	.lk svg { width: 13px; height: 13px; }
	@media (pointer: coarse) { .sb { width: 40px; height: 40px; } .box { height: 40px; } }
</style>
