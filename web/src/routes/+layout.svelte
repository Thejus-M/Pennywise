<script lang="ts">
	import '#lib/tokens.css';
	import { onMount } from 'svelte';
	import { onNavigate } from '$app/navigation';
	import { reduced, pageDirection } from '#lib/motion.ts';
	import { store } from '#lib/store.svelte.ts';
	import { api, setUnauthorizedHandler } from '#lib/api.ts';
	import { applyPrefs, toggleAmounts } from '#lib/prefs.ts';
	import Toasts from '#lib/ui/Toasts.svelte';
	import Login from '#lib/sections/Login.svelte';
	import Rail from '#lib/shell/Rail.svelte';
	import Activity from '#lib/shell/Activity.svelte';
	import LoginDialog from '#lib/shell/LoginDialog.svelte';
	import CommandPalette from '#lib/shell/CommandPalette.svelte';
	import TabBar from '#lib/shell/TabBar.svelte';
	import KeyHelp from '#lib/shell/KeyHelp.svelte';

	let { children } = $props();
	let state = $state<'checking' | 'in' | 'out'>('checking');

	function start() {
		state = 'in';
		store.init();
	}

	// Pose to pose: the page swap runs as a view transition where supported.
	onNavigate((nav) => {
		const doc = document as Document & { startViewTransition?: (cb: () => Promise<void>) => { finished: Promise<void> } };
		if (!doc.startViewTransition || reduced() || nav.from?.url.pathname === nav.to?.url.pathname) return;
		// The page gets its view-transition-name only while a swap runs. A
		// name kept all the time makes the whole page one isolated layer
		// (QA R1-2 residual: blank bands while flinging a long list).
		const root = document.documentElement;
		// Direction: moving right in the tab order slides the page left, back slides it right.
		const dir = pageDirection(nav.from?.url.pathname, nav.to?.url.pathname);
		root.classList.add('vt', `vt-${dir}`);
		return new Promise((resolve) => {
			const t = doc.startViewTransition!(async () => {
				resolve();
				await nav.complete;
			});
			t.finished.finally(() => root.classList.remove('vt', 'vt-forward', 'vt-back', 'vt-none'));
		});
	});

	// Global keys: h hides or shows every amount.
	function keys(e: KeyboardEvent) {
		const el = e.target as HTMLElement | null;
		const typing = !!el && (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement || el.isContentEditable);
		if (typing || e.ctrlKey || e.metaKey || e.altKey) return;
		if (e.key === 'h') {
			e.preventDefault();
			store.toast(toggleAmounts() ? 'Amounts hidden. Press h to show them.' : 'Amounts shown.', '', undefined, 'amounts');
		}
	}

	onMount(async () => {
		applyPrefs();
		setUnauthorizedHandler(() => (state = 'out'));
		try {
			const s = await api.get<{ loggedIn: boolean }>('/session');
			if (s.loggedIn) start();
			else state = 'out';
		} catch {
			// Server not reachable: show the cached data read-only.
			start();
			store.offline = true;
		}
	});
</script>

<svelte:window onkeydown={keys} />

{#if state === 'in'}
	<div class="app" class:wide={store.wide}>
		{#if store.wide}<Rail />{/if}
		<div class="content">
			<div class="activity"><Activity /></div>
			{@render children()}
		</div>
	</div>
	{#if !store.wide}<TabBar />{/if}
	<LoginDialog />
	<CommandPalette />
	{#if store.wide}<KeyHelp />{/if}
{:else if state === 'out'}
	<Login onlogin={start} />
{/if}
<Toasts />

<style>
	.app.wide {
		display: flex;
		min-height: 100dvh;
	}
	.content {
		flex: 1;
		min-width: 0;
	}
	:global(html.vt) .content {
		view-transition-name: main;
	}
	.activity {
		position: sticky;
		top: 0;
		z-index: 30;
		padding: 0 8px;
	}
	.activity:empty {
		display: none;
	}
	.app:not(.wide) .content {
		padding-bottom: calc(72px + env(safe-area-inset-bottom));
	}
	.app.wide .activity {
		padding: 12px 24px 0;
	}
	/* Only the floating status pill (or nothing): no room taken. */
	.activity:not(:has(:global(.bar))) {
		padding: 0;
	}
</style>
