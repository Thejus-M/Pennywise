/* eslint-disable @typescript-eslint/no-explicit-any */
// Passkeys (WebAuthn): the browser part. The PC checks them (server/src/passkey.rs).
import { startAuthentication, startRegistration } from '@simplewebauthn/browser';
import { api } from './api';
import { deviceId } from './lock';

/** Log in with a passkey. Returns this device's key (opens the saved data), or ''. */
export async function passkeyLogin(): Promise<string> {
	const s = await api.post<{ id: string; options: any }>('/passkey/login/start', {});
	const credential = await startAuthentication({ optionsJSON: s.options.publicKey });
	const r = await api.post<{ deviceKey?: string }>('/passkey/login/finish', { id: s.id, credential, device: deviceId() });
	return r.deviceKey ?? '';
}

/** Add a passkey on this device (needs the password or passcode again first). */
export async function passkeyAdd(name: string): Promise<void> {
	const s = await api.post<{ id: string; options: any }>('/passkey/register/start', { name });
	const credential = await startRegistration({ optionsJSON: s.options.publicKey });
	await api.post('/passkey/register/finish', { id: s.id, credential });
}

export const deviceKey = async () => (await api.post<{ key: string }>('/device-key', { device: deviceId() })).key;
