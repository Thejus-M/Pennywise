// Small motion helpers. Every effect is skipped when the user asks for
// reduced motion.

export const reduced = () =>
	typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Squash and stretch: the element squeezes while pressed and springs back
 *  (CSS in tokens.css: .pressable / .pressed). */
export function press(node: HTMLElement) {
	node.classList.add('pressable');
	const down = () => !reduced() && node.classList.add('pressed');
	const up = () => node.classList.remove('pressed');
	node.addEventListener('pointerdown', down);
	for (const e of ['pointerup', 'pointerleave', 'pointercancel']) node.addEventListener(e, up);
	return {
		destroy() {
			node.removeEventListener('pointerdown', down);
			for (const e of ['pointerup', 'pointerleave', 'pointercancel']) node.removeEventListener(e, up);
		}
	};
}

/** Secondary action: a number counts from its old value to the new one
 *  (240 ms, ease-out). `format` turns the number into the shown text. */
export function countUp(node: HTMLElement, params: { value: number; format: (n: number) => string }) {
	let current = params.value;
	let fmt = params.format;
	let frame = 0;
	node.textContent = fmt(current);
	function run(to: number) {
		cancelAnimationFrame(frame);
		if (reduced() || !Number.isFinite(to) || to === current) {
			current = to;
			node.textContent = fmt(to);
			return;
		}
		const from = current;
		const start = performance.now();
		const step = (now: number) => {
			const t = Math.min(1, (now - start) / 240);
			const e = 1 - Math.pow(1 - t, 3);
			current = from + (to - from) * e;
			node.textContent = fmt(current);
			if (t < 1) frame = requestAnimationFrame(step);
			else {
				current = to;
				node.textContent = fmt(to);
			}
		};
		frame = requestAnimationFrame(step);
	}
	return {
		update(p: { value: number; format: (n: number) => string }) {
			fmt = p.format;
			run(p.value);
		},
		destroy() {
			cancelAnimationFrame(frame);
		}
	};
}

/** Exaggerated feedback: re-run a one-shot CSS animation class (pop, shake, flash, pulse). */
export function replay(node: Element | null | undefined, cls: 'pop' | 'shake' | 'flash' | 'pulse') {
	if (!node || reduced()) return;
	node.classList.remove(cls);
	void (node as HTMLElement).offsetWidth;
	node.classList.add(cls);
	node.addEventListener('animationend', () => node.classList.remove(cls), { once: true });
}
