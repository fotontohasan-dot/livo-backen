// public/js/db-live-launcher.js in jsdom: overlay, launch POST, error toast, sweep on return.
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('../helpers/jsdomTrack');

const SRC = fs.readFileSync(path.join(__dirname, '../../public/js/db-live-launcher.js'), 'utf8');
const BAR = fs.readFileSync(path.join(__dirname, '../../public/js/game-return-bar.js'), 'utf8');

function setup({ url = 'https://bet420.net/games', auth = '1', responses = {} } = {}) {
  const dom = new JSDOM(`<!doctype html><html lang="en"><head><meta name="csrf-token" content="tok123"></head><body>
    <span class="js-balance">0</span>
    <a id="card" href="/games/launch/db-live/type-2001">Baccarat</a>
    <button id="btn" data-db-live-launch="table-B01">B01</button>
    <a id="other" href="/games/launch/mock/x">Other</a></body></html>`, { url, runScripts: 'outside-only', pretendToBeVisual: true });
  const w = dom.window;
  const calls = [];
  w.fetch = (u, opts = {}) => {
    calls.push({ url: u, opts });
    const key = Object.keys(responses).find((k) => u.indexOf(k) !== -1);
    const r = key ? responses[key] : { status: 200, body: { success: true } };
    return Promise.resolve({ status: r.status, redirected: false, url: u, json: () => Promise.resolve(r.body) });
  };
  // emulate <script data-auth> as document.currentScript
  const s = w.document.createElement('script');
  s.setAttribute('data-auth', auth);
  Object.defineProperty(w.document, 'currentScript', { value: s, configurable: true });
  w.eval(BAR);
  w.eval(SRC);
  return { w, calls, dom };
}
const flush = () => new Promise((r) => setTimeout(r, 20));

test('clicking a DB Live card shows the overlay, POSTs launch with CSRF + idempotency, then navigates', async () => {
  const assign = jest.fn();
  const { w, calls } = setup({ responses: { '/api/live-casino/launch': { status: 200, body: { success: true, url: 'https://game.example/x', walletMode: 'transfer' } } } });
  w.__dbLiveNavigate = assign;
  w.document.getElementById('card').dispatchEvent(new w.MouseEvent('click', { bubbles: true, cancelable: true, button: 0 }));
  expect(w.document.body.textContent).toMatch(/Opening live casino/);
  await flush();
  const launch = calls.find((c) => c.url === '/api/live-casino/launch');
  expect(JSON.parse(launch.opts.body)).toMatchObject({ gameTypeId: '2001' });
  expect(launch.opts.headers['X-CSRF-Token']).toBe('tok123');
  expect(launch.opts.headers['Idempotency-Key']).toMatch(/^web-[0-9a-f]{24}$/);
  expect(assign).toHaveBeenCalledWith('https://game.example/x');
  expect(w.sessionStorage.getItem('dbLiveLaunched')).toBe('1');
});

test('provider error → overlay hidden and toast with the server message', async () => {
  const { w } = setup({ responses: { '/api/live-casino/launch': { status: 503, body: { success: false, error: 'Live casino is under maintenance.' } } } });
  w.document.getElementById('btn').dispatchEvent(new w.MouseEvent('click', { bubbles: true, cancelable: true, button: 0 }));
  await flush();
  const alert = w.document.querySelector('[role="alert"]');
  expect(alert.textContent).toBe('Live casino is under maintenance.');
  expect(w.document.querySelector('[role="status"]').style.display).toBe('none');
});

test('other providers are not intercepted; guests are sent to login', async () => {
  const { w, calls } = setup({ auth: '0' });
  const ev = new w.MouseEvent('click', { bubbles: true, cancelable: true, button: 0 });
  w.document.getElementById('other').dispatchEvent(ev);
  expect(calls.find((c) => /launch/.test(c.url))).toBeUndefined();
});

const arrive = (state, extra = {}) => setup({
  url: 'https://bet420.net/games?from=db-live',
  responses: {
    '/api/live-casino/arrived': { status: 200, body: { success: true, state, ...extra } },
    '/api/live-casino/sweep': { status: 200, body: { success: true, swept: 55, transfer: { status: 'success', amount: 55 } } },
    '/coins/balance': { status: 200, body: { success: true, coins: 155 } }
  }
});

test('returning with ?from=db-live only reports the arrival, cleans the URL and refreshes the balance', async () => {
  const { w, calls } = arrive('returned', { swept: 55 });
  await flush(); await flush();
  expect(calls.map((c) => c.url)).toEqual(['/api/live-casino/arrived', '/coins/balance']);
  expect(w.location.search).toBe('');
  expect(w.document.querySelector('.js-balance').textContent).toBe('155');
  expect(w.document.querySelector('[role="alert"]').textContent).toMatch(/returned to your wallet/);
});

test.each([['watching', true], ['open_bets', true], ['transfer_pending', false]])('money still in the game (%s) is shown in the bar', async (state, button) => {
  const { w, calls } = arrive(state, { balance: 55 });
  await flush(); await flush();
  const bar = w.document.querySelector('[data-game-return="db-live"]');
  expect(bar).not.toBeNull();
  if (state !== 'transfer_pending') expect(bar.textContent).toContain('৳55');
  expect(!!bar.querySelector('button')).toBe(button);
  expect(calls.some((c) => c.url === '/api/live-casino/sweep')).toBe(false);
  if (!button) return;
  bar.querySelector('button').click();
  await flush(); await flush();
  expect(calls.some((c) => c.url === '/api/live-casino/sweep')).toBe(true);
  expect(w.document.querySelector('[data-game-return]')).toBeNull();
});

test('nothing left in the game: no bar', async () => {
  const { w } = arrive('done', { balance: 0 });
  await flush(); await flush();
  expect(w.document.querySelector('[data-game-return]')).toBeNull();
});

test('"return now" refused by the provider (97788 bonus turnover) shows the provider note', async () => {
  const note = 'Your live casino bonus turnover is not completed yet, so the balance cannot be withdrawn.';
  const { w } = setup({
    responses: { '/api/live-casino/sweep': { status: 400, body: { success: false, code: '97788', error: note, transfer: { status: 'failed', note } } }, '/coins/balance': { status: 200, body: { success: true, coins: 1 } } }
  });
  await w.DbLiveLauncher.sweep();
  await flush();
  expect(w.document.querySelector('[role="alert"]').textContent).toBe(note);
});
