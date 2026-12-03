<script lang="ts">
	// The passcode screen. "unlock": opens the data saved on this device (works offline); when the PC is
	// reachable and the session ran out, the same passcode logs in. "setup": turns the lock on for this
	// device with the pennywise passcode (checked by the PC once).
	import { api } from '#lib/api.ts';
	import * as L from '#lib/lock.ts';
	import { cacheWipe } from '#lib/cache.ts';
	import { replay } from '#lib/motion.ts';
	import { deviceKey, passkeyLogin } from '#lib/passkey.ts';
	// a passkey can open this device when the PC is reachable by its passkey name and the device was set up for it
	let passkeyOk = $state(false);
	$effect(() => {
		if (mode !== 'unlock' || !L.hasPasskeyWrap()) return;
		api.get<{ passkeyHere?: boolean; passkey?: boolean }>('/session').then((s) => (passkeyOk = !!(s.passkeyHere && s.passkey))).catch(() => null);
	});
	async function withPasskey() {
		busy = true;
		error = '';
		try {
			const k = await passkeyLogin();
			if (k && (await L.unlockWithDeviceKey(k))) return ondone();
			wrong('The passkey worked, but the data saved on this device did not open. Use the passcode.');
		} catch (e) {
			wrong((e as Error).message);
		} finally {
			busy = false;
		}
	}

	let { mode, ondone, onskip }: { mode: 'unlock' | 'setup'; ondone: () => void; onskip?: () => void } = $props();
	let digits = $state<string[]>(['', '', '', '', '', '']);
	let boxes: HTMLInputElement[] = [];
	let error = $state('');
	let busy = $state(false);
	let formEl = $state<HTMLElement>();

	function setDigit(i: number, v: string) {
		const clean = v.replace(/\D/g, '');
		if (clean.length > 1) return fill(clean);
		digits[i] = clean;
		if (clean && i < 5) boxes[i + 1]?.focus();
		if (digits.every((d) => d)) submit();
	}
	function fill(code: string) {
		const c = code.replace(/\D/g, '').slice(0, 6).split('');
		digits = [...c, ...Array(6 - c.length).fill('')];
		boxes[Math.min(c.length, 5)]?.focus();
		if (c.length === 6) submit();
	}
	function key(i: number, e: KeyboardEvent) {
		if (e.key === 'Backspace' && !digits[i] && i > 0) boxes[i - 1]?.focus();
	}
	function wrong(msg: string) {
		error = msg;
		digits = ['', '', '', '', '', ''];
		boxes[0]?.focus();
		if (formEl) replay(formEl, 'shake');
	}
	async function submit() {
		if (busy) return;
		const code = digits.join('');
		busy = true;
		error = '';
		try {
			if (mode === 'setup') {
				await api.post('/reauth', { passcode: code });       // the PC says it is the right passcode
				await L.setup(code, await deviceKey().catch(() => ''));
				ondone();
				return;
			}
			const r = await L.unlock(code, cacheWipe);
			if (r === 'wiped') {
				wrong('Too many wrong passcodes. The data saved on this device was removed. Log in again.');
				setTimeout(() => location.reload(), 2500);
				return;
			}
			if (r === 'wrong') return wrong(`Wrong passcode. ${L.MAX_FAILS - L.fails()} tries left before the saved data is removed.`);
			// the session may have run out: the passcode logs in too (no harm when it did not, or when offline)
			try {
				const s = await api.get<{ loggedIn: boolean }>('/session');
				if (!s.loggedIn) await api.post('/login', { passcode: code });
			} catch { /* offline: the saved data opens read only */ }
			ondone();
		} catch (e) {
			wrong((e as Error).message);
		} finally {
			busy = false;
		}
	}
</script>

<main class="lock">
	<div class="box" bind:this={formEl}>
		<img src="/icon.svg" alt="" width="44" height="44" />
		<h1>{mode === 'setup' ? 'Lock this device' : 'pennywise is locked'}</h1>
		<p class="sub">{mode === 'setup' ? 'Type your 6-digit passcode. The data saved on this device is then locked with it, and opens only with it, also offline.' : 'Type your passcode.'}</p>
		<div class="digits" role="group" aria-label="Passcode">
			{#each digits as d, i (i)}
				<!-- svelte-ignore a11y_autofocus -->
				<input bind:this={boxes[i]} type="password" inputmode="numeric" autocomplete="off" maxlength="6" value={d} autofocus={i === 0}
					aria-label="Digit {i + 1}" oninput={(e) => setDigit(i, (e.currentTarget as HTMLInputElement).value)} onkeydown={(e) => key(i, e)}
					onpaste={(e) => { e.preventDefault(); fill(e.clipboardData?.getData('text') ?? ''); }} />
			{/each}
		</div>
		{#if error}<p class="err" role="alert">{error}</p>{/if}
		{#if busy}<p class="sub">Checking…</p>{/if}
		{#if passkeyOk}<button class="pk" onclick={withPasskey} disabled={busy}>Unlock with passkey</button>{/if}
		{#if onskip}<button class="link" onclick={onskip}>{mode === 'setup' ? 'Not now' : 'Use the password'}</button>{/if}
	</div>
</main>

<style>
	.lock { position: fixed; inset: 0; z-index: 200; display: grid; place-items: center; padding: 16px; background: var(--bg); }
	.box { display: grid; justify-items: center; gap: 12px; width: min(100%, 360px); text-align: center; }
	h1 { margin: 0; font-size: 20px; }
	.sub { margin: 0; color: var(--dim-2); font-size: 13px; line-height: 1.45; }
	.digits { display: flex; gap: 8px; margin: 8px 0; }
	.digits input { width: 44px; height: 52px; border: 1px solid var(--sep); border-radius: 12px; background: var(--chip); color: var(--fg); font: inherit; font-size: 22px; text-align: center; }
	.digits input:focus { outline: none; border-color: var(--accent); }
	.err { margin: 0; color: var(--debit); font-size: 13px; }
	.pk { height: 40px; padding: 0 20px; border: 0; border-radius: 12px; background: var(--chip); color: var(--fg); font: inherit; font-weight: 600; cursor: pointer; }
	.link { border: 0; background: none; color: var(--accent-text, var(--accent)); font: inherit; font-size: 13px; cursor: pointer; }
</style>
