import { describe, expect, it } from 'vitest';
import * as M from './model/widget.js';
import { filterToQuery, queryToFilter } from './urlFilter';

describe('filters in the URL', () => {
	it('round-trips every part', () => {
		const f = { ...M.defaultFilter(), q: 'swiggy', dir: 'out', tracked: 'untracked', accounts: ['b', 'a'], min: 100, from: '2026-04-01', to: '2027-03-31' };
		const q = filterToQuery(f, 'Food Out');
		expect(q).toBe('q=swiggy&dir=out&tracked=untracked&acct=a%2Cb&min=100&from=2026-04-01&to=2027-03-31&cat=Food+Out');
		const back = queryToFilter(new URLSearchParams(q), M.defaultFilter(), ['a', 'b'])!;
		expect(back.category).toBe('Food Out');
		expect(back.filter).toEqual({ ...f, accounts: ['a', 'b'] });
	});
	it('the default filter is an empty query, and an empty query is no filter', () => {
		expect(filterToQuery(M.defaultFilter())).toBe('');
		expect(queryToFilter(new URLSearchParams(''), M.defaultFilter(), [])).toBeNull();
	});
	it('drops unknown values and accounts', () => {
		const back = queryToFilter(new URLSearchParams('dir=sideways&acct=zzz&month=2026-13&min=-5'), M.defaultFilter(), ['a'])!;
		expect(back.filter).toEqual(M.defaultFilter());
	});
});
