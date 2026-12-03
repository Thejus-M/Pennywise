<script lang="ts">
	import { api } from '#lib/api.ts';
	import { replay } from '#lib/motion.ts';
	let formEl = $state<HTMLFormElement>();
	let { onlogin }: { onlogin: () => void } = $props();
	let password = $state('');
	let passcode = $state('');
	// the server has a passcode: log in with it; the password stays one tap away
	let usePasscode = $state(false);
	let passkey = $state(false);
	$effect(() => {
		api.get<{ passcode?: boolean; passkey?: boolean }>('/session').then((s) => { usePasscode = !!s.passcode; passkey = !!s.passkey; }).catch(() => null);
	});
	async function withPasskey() {
		busy = true;
		error = '';
		try {
			const { passkeyLogin } = await import('#lib/passkey.ts');
			await passkeyLogin();
			onlogin();
		} catch (err) {
			error = (err as Error).message;
		} finally {
			busy = false;
		}
	}
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await api.post('/login', usePasscode ? { passcode } : { password });
			onlogin();
		} catch (err) {
			error = (err as Error).message;
			replay(formEl, 'shake');
		} finally {
			busy = false;
		}
	}
</script>

<main>
	<form onsubmit={submit} bind:this={formEl} class="enter">
		<img src="/icon.svg" alt="" width="48" height="48" />
		<h1>pennywise</h1>
		{#if passkey}<button type="button" class="btn" onclick={withPasskey} disabled={busy}>Log in with passkey</button>{/if}
		{#if usePasscode}
			<label>
				<span class="label">Passcode</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input type="password" inputmode="numeric" maxlength="6" bind:value={passcode} autocomplete="off" autofocus required />
			</label>
		{:else}
			<label>
				<span class="label">Password</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input type="password" bind:value={password} autocomplete="current-password" autofocus required />
			</label>
		{/if}
		{#if error}<p class="cap debit" role="alert">{error}</p>{/if}
		<button class="btn" disabled={busy || !(usePasscode ? passcode.length === 6 : password)}>{busy ? 'Checking…' : 'Log in'}</button>
		<button type="button" class="link-sw" onclick={() => { usePasscode = !usePasscode; error = ''; }}>{usePasscode ? 'Use the password instead' : 'Use the passcode'}</button>
		<p class="cap dim3">Set or change the password on the PC with <code>penniwise setup</code>.</p>
	</form>
</main>

<style>
	.link-sw { border: 0; background: none; color: var(--dim-2); font: inherit; font-size: var(--fs-caption); cursor: pointer; }
	main {
		min-height: 100dvh;
		display: grid;
		place-items: center;
		padding: 16px;
	}
	form {
		width: min(100%, calc(260 * var(--dp)));
		display: grid;
		gap: calc(10 * var(--dp));
	}
	h1 {
		margin: 0 0 calc(6 * var(--dp));
		font-size: var(--fs-title);
	}
	label {
		display: grid;
		gap: calc(4 * var(--dp));
	}
	.label {
		font-size: var(--fs-caption);
		font-weight: 600;
		color: var(--dim-2);
	}
	input {
		height: calc(30 * var(--dp));
		padding: 0 calc(10 * var(--dp));
		border-radius: calc(8 * var(--dp));
		background: var(--chip);
		border: 1px solid transparent;
	}
	input:focus {
		border-color: var(--accent);
	}
	.btn {
		height: calc(28 * var(--dp));
		border-radius: var(--radius);
		color: var(--accent);
		font-weight: 600;
		background: rgb(var(--accent-rgb) / 0.06);
		border: 1px solid rgb(var(--accent-rgb) / 0.4);
	}
	.btn:disabled {
		opacity: 0.5;
	}
	p {
		margin: 0;
	}
	code {
		color: var(--fg);
	}
</style>
