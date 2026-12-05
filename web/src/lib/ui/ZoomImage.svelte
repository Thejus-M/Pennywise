<script lang="ts">
	// A bill photo you can zoom (buttons, wheel, pinch), drag when zoomed, and turn 90°.
	// Used wherever a bill's photo is shown large. The view only: nothing is saved.
	let { src, alt = '' }: { src: string; alt?: string } = $props();

	let scale = $state(1);
	let turn = $state(0); // quarter turns
	let x = $state(0);
	let y = $state(0);
	const MIN = 1;
	const MAX = 6;

	// a new photo starts plain
	$effect(() => {
		void src;
		scale = 1;
		turn = 0;
		x = y = 0;
	});

	const clamp = (v: number) => Math.min(MAX, Math.max(MIN, v));
	function zoomBy(f: number) {
		scale = clamp(scale * f);
		if (scale === 1) x = y = 0;
	}
	function onWheel(e: WheelEvent) {
		if (!e.ctrlKey && scale === 1 && Math.abs(e.deltaY) < 40) return; // a plain small scroll still scrolls the page
		e.preventDefault();
		zoomBy(e.deltaY < 0 ? 1.15 : 1 / 1.15);
	}
	// drag to move when zoomed; two fingers to pinch
	const pts = new Map<number, { x: number; y: number }>();
	let pinch0 = 0;
	let scale0 = 1;
	function down(e: PointerEvent) {
		pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
		if (pts.size === 2) {
			const [a, b] = [...pts.values()];
			pinch0 = Math.hypot(a.x - b.x, a.y - b.y);
			scale0 = scale;
		}
	}
	function move(e: PointerEvent) {
		const p = pts.get(e.pointerId);
		if (!p) return;
		if (pts.size === 2) {
			pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
			const [a, b] = [...pts.values()];
			if (pinch0) scale = clamp((scale0 * Math.hypot(a.x - b.x, a.y - b.y)) / pinch0);
			return;
		}
		if (scale > 1) {
			x += e.clientX - p.x;
			y += e.clientY - p.y;
		}
		pts.set(e.pointerId, { x: e.clientX, y: e.clientY });
	}
	function up(e: PointerEvent) {
		pts.delete(e.pointerId);
		if (pts.size < 2) pinch0 = 0;
	}
	function reset() {
		scale = 1;
		turn = 0;
		x = y = 0;
	}
	function keys(e: KeyboardEvent) {
		if (e.key === '+' || e.key === '=') zoomBy(1.25);
		else if (e.key === '-') zoomBy(0.8);
		else if (e.key === 'r' || e.key === 'R') turn = (turn + 1) % 4;
		else if (e.key === '0') reset();
		else return;
		e.preventDefault();
	}
</script>

<div class="zi">
	<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (a zoom surface: wheel, drag, pinch; keys + - R 0) -->
	<div
		class="stage"
		class:zoomed={scale > 1}
		role="img"
		aria-label={alt || 'Photo of the bill'}
		tabindex="0"
		onwheel={onWheel}
		onpointerdown={down}
		onpointermove={move}
		onpointerup={up}
		onpointercancel={up}
		ondblclick={() => (scale > 1 ? reset() : zoomBy(2))}
		onkeydown={keys}
	>
		<img {src} {alt} draggable="false" style="transform: translate({x}px, {y}px) scale({scale}) rotate({turn * 90}deg)" />
	</div>
	<div class="tools" role="group" aria-label="Photo view">
		<button onclick={() => zoomBy(0.8)} aria-label="Zoom out" title="Zoom out (−)" disabled={scale <= MIN}>−</button>
		<span class="pct num" aria-live="polite">{Math.round(scale * 100)}%</span>
		<button onclick={() => zoomBy(1.25)} aria-label="Zoom in" title="Zoom in (+)" disabled={scale >= MAX}>+</button>
		<button onclick={() => (turn = (turn + 1) % 4)} aria-label="Rotate 90 degrees" title="Rotate 90° (R)">⟳</button>
		<button onclick={reset} aria-label="Reset the view" title="Reset (0)" disabled={scale === 1 && turn === 0}>Reset</button>
	</div>
</div>

<style>
	.zi {
		position: relative;
		display: grid;
		min-height: 0;
		height: 100%;
	}
	.stage {
		overflow: hidden;
		display: grid;
		place-items: center;
		min-height: 0;
		touch-action: none;
		cursor: zoom-in;
		border-radius: 10px;
	}
	.stage.zoomed {
		cursor: grab;
	}
	.stage:active.zoomed {
		cursor: grabbing;
	}
	.stage:focus-visible {
		outline: 2px solid var(--accent, currentColor);
		outline-offset: 2px;
	}
	img {
		max-width: 100%;
		max-height: 100%;
		object-fit: contain;
		transform-origin: center;
		transition: transform 160ms cubic-bezier(0.23, 1, 0.32, 1);
		user-select: none;
	}
	.tools {
		position: absolute;
		right: 8px;
		bottom: 8px;
		display: flex;
		align-items: center;
		gap: 2px;
		padding: 4px;
		border-radius: 12px;
		background: rgb(0 0 0 / 0.55);
		color: #fff;
		backdrop-filter: blur(6px);
	}
	.tools button {
		min-width: 32px;
		height: 32px;
		padding: 0 8px;
		border-radius: 8px;
		font-size: 16px;
		font-weight: 600;
		color: inherit;
	}
	.tools button:hover:not(:disabled) {
		background: rgb(255 255 255 / 0.15);
	}
	.tools button:disabled {
		opacity: 0.4;
	}
	.pct {
		min-width: 44px;
		text-align: center;
		font-size: 12px;
	}
	@media (prefers-reduced-motion: reduce) {
		img {
			transition: none;
		}
	}
</style>
