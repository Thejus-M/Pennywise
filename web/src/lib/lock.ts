// The passcode lock of this device: the data saved for offline use (IndexedDB, lib/cache) is encrypted with
// a key made from the 6-digit passcode (PBKDF2-SHA256, AES-GCM). The key lives only in memory: after a
// reload or a lock, the passcode must be typed again before the saved data can be read.

const SALT = 'pw.lock.salt';
const CHECK = 'pw.lock.check';
const FAILS = 'pw.lock.fails';
const ROUNDS = 300_000;
export const MAX_FAILS = 10;

let key: CryptoKey | null = null;

function b64(u: Uint8Array): string {
	let s = '';
	for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000));   // in chunks: a big snapshot overflowed the stack
	return btoa(s);
}
const unb64 = (s: string): Uint8Array<ArrayBuffer> => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
function ls(k: string): string | null {
	try { return localStorage.getItem(k); } catch { return null; }
}
function lsSet(k: string, v: string | null) {
	try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } catch { /* blocked */ }
}

/** This device has a passcode lock. */
export function hasLock(): boolean {
	return !!ls(SALT) && !!ls(CHECK);
}
export function unlocked(): boolean {
	return !!key;
}
export function fails(): number {
	return Number(ls(FAILS)) || 0;
}

async function derive(passcode: string, salt: Uint8Array<ArrayBuffer>): Promise<CryptoKey> {
	const base = await crypto.subtle.importKey('raw', new TextEncoder().encode(passcode), 'PBKDF2', false, ['deriveKey']);
	return crypto.subtle.deriveKey({ name: 'PBKDF2', hash: 'SHA-256', salt, iterations: ROUNDS }, base, { name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
}

export async function seal(text: string, k: CryptoKey | null = key): Promise<string> {
	if (!k) throw new Error('locked');
	const iv = crypto.getRandomValues(new Uint8Array(12));
	const ct = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, k, new TextEncoder().encode(text)));
	return 'enc1:' + b64(iv) + ':' + b64(ct);
}
export async function unseal(v: string, k: CryptoKey | null = key): Promise<string | null> {
	if (!k || !v.startsWith('enc1:')) return null;
	const [, iv, ct] = v.split(':');
	try {
		const pt = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: unb64(iv) }, k, unb64(ct));
		return new TextDecoder().decode(pt);
	} catch {
		return null;
	}
}

/** Turn the lock on for this device (or change its passcode). The caller saves the data again. */
export async function setup(passcode: string): Promise<void> {
	const salt = crypto.getRandomValues(new Uint8Array(16));
	const k = await derive(passcode, salt);
	lsSet(SALT, b64(salt));
	lsSet(CHECK, await seal('pennywise', k));
	lsSet(FAILS, null);
	key = k;
}

/** 'ok', 'wrong', or 'wiped' (too many wrong tries: the saved data is gone). */
export async function unlock(passcode: string, wipe: () => Promise<void>): Promise<'ok' | 'wrong' | 'wiped'> {
	const salt = ls(SALT), check = ls(CHECK);
	if (!salt || !check) return 'ok';
	const k = await derive(passcode, unb64(salt));
	if ((await unseal(check, k)) === 'pennywise') {
		key = k;
		lsSet(FAILS, null);
		return 'ok';
	}
	const n = fails() + 1;
	lsSet(FAILS, String(n));
	if (n >= MAX_FAILS) {
		await wipe();
		forget();
		return 'wiped';
	}
	return 'wrong';
}

/** Lock now: the key leaves memory. */
export function lock() {
	key = null;
}
/** Turn the lock off on this device (its saved data must be wiped by the caller). */
export function forget() {
	key = null;
	lsSet(SALT, null);
	lsSet(CHECK, null);
	lsSet(FAILS, null);
}
