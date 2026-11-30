import { describe, expect, it } from 'vitest';
import { hideLabel, parseHide } from './prefs';

describe('hide amounts modes', () => {
	it('reads the saved mode; an old "1" means all', () => {
		expect([parseHide('1'), parseHide('all'), parseHide('bal'), parseHide(''), parseHide(null), parseHide('x')]).toEqual(['all', 'all', 'bal', '', '', '']);
	});
	it('names each mode', () => {
		expect([hideLabel('all'), hideLabel('bal'), hideLabel('')]).toEqual(['All amounts hidden', 'Bank balances hidden', 'Amounts shown']);
	});
});
