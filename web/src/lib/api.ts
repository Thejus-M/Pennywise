// Thin client for the pennywise server.

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string
	) {
		super(message);
	}
}

// A PC out of reach (the phone off the home Wi-Fi) does not answer at all: without a limit a request
// hangs until the browser gives up (tens of seconds) and the page waits with it. A request past its
// limit fails like any network error, so the app treats it as offline and keeps the saved data.
const LIMIT_MS = { GET: 8_000, write: 30_000, snapshot: 20_000 };
function limit(ms: number): AbortSignal | undefined {
	try {
		return AbortSignal.timeout(ms);
	} catch {
		return undefined; // an older browser: no limit
	}
}

/** Offline the app is read only: a change is refused at once (the login and the passcode still go). */
const ALWAYS = /^\/(login|reauth|session)\b/;
async function call<T>(method: string, path: string, body?: unknown): Promise<T> {
	if (method !== 'GET' && !ALWAYS.test(path) && typeof document !== 'undefined' && document.documentElement.dataset.offline === '1') {
		throw new ApiError(0, 'Offline: read only. Changes work again when the PC is reachable.');
	}
	const res = await fetch(`/api${path}`, {
		method,
		signal: limit(method === 'GET' ? LIMIT_MS.GET : LIMIT_MS.write),
		headers: body === undefined ? undefined : { 'content-type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body),
		credentials: 'same-origin'
	});
	if (!res.ok) {
		let msg = res.statusText;
		try {
			msg = (await res.json()).error ?? msg;
		} catch {
			/* no JSON body */
		}
		if (res.status === 401) onUnauthorized?.();
		throw new ApiError(res.status, msg);
	}
	return res.json() as Promise<T>;
}

export let onUnauthorized: (() => void) | undefined;
export function setUnauthorizedHandler(fn: () => void) {
	onUnauthorized = fn;
}

export const api = {
	get: <T>(p: string) => call<T>('GET', p),
	post: <T>(p: string, body: unknown = {}) => call<T>('POST', p, body),
	del: <T>(p: string) => call<T>('DELETE', p)
};

/** GET /api/snapshot with an ETag. Returns null when unchanged (304). */
export async function getSnapshot(etag: string | null, part?: 'summary'): Promise<{ text: string; etag: string } | null> {
	const res = await fetch(part ? `/api/snapshot?part=${part}` : '/api/snapshot', {
		headers: etag ? { 'if-none-match': etag } : {},
		credentials: 'same-origin',
		signal: limit(LIMIT_MS.snapshot)
	});
	if (res.status === 304) return null;
	if (res.status === 401) {
		onUnauthorized?.();
		throw new ApiError(401, 'log in first');
	}
	if (!res.ok) {
		let msg = res.statusText;
		try {
			msg = (await res.json()).error ?? msg;
		} catch {
			/* empty */
		}
		throw new ApiError(res.status, msg);
	}
	return { text: await res.text(), etag: res.headers.get('etag') ?? '' };
}

/** Reads a small value from localStorage; never throws. */
export function load(key: string): string | null {
	try {
		return localStorage.getItem(key);
	} catch {
		return null;
	}
}
export function save(key: string, value: string | null) {
	try {
		if (value === null) localStorage.removeItem(key);
		else localStorage.setItem(key, value);
	} catch {
		/* storage full or blocked: the app works without it */
	}
}
