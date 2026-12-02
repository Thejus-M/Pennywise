/** Sends an error the page hit to the PC (~/.local/state/penniwise/client-errors.log), once per message per load. */
const sent = new Set<string>();
export function clientLog(where: string, err: unknown): void {
	try {
		const e = err as { message?: string; stack?: string };
		const message = String(e?.message ?? err).slice(0, 400);
		const key = where + message;
		if (sent.has(key) || sent.size > 20) return;
		sent.add(key);
		const body = JSON.stringify({ where, url: location.pathname, message, stack: String(e?.stack ?? '').slice(0, 1500) });
		fetch('/api/client-log', { method: 'POST', body, headers: { 'content-type': 'application/json' }, keepalive: true }).catch(() => undefined);
	} catch {
		/* never throws */
	}
}

/** A fetch that never reached the server (not a code error). */
export function isNetworkError(e: unknown): boolean {
	return e instanceof TypeError && /fetch|network|load failed/i.test(e.message);
}
