const { liveCasinoAutoSweep, markLaunched } = require('../middleware/liveCasinoAutoSweep');

const mkReq = (over = {}) => ({
  method: 'GET', path: '/profile', get: () => 'text/html',
  session: { user: { id: 7 }, liveLaunchAt: Date.now() - 1000 }, ...over
});
const setup = (onArrival, o = {}) => liveCasinoAutoSweep({ getService: () => ({ onArrival }), throttleMs: 0, ...o });
const run = (mw, req) => { const next = jest.fn(); mw(req, {}, next); return next; };
const settle = () => new Promise((r) => setImmediate(r));

describe('liveCasinoAutoSweep', () => {
  test('reports the arrival and lets the page go at once, even if the provider never answers', () => {
    const onArrival = jest.fn(() => new Promise(() => {}));
    const next = run(setup(onArrival), mkReq());
    expect(next).toHaveBeenCalledTimes(1);           // same tick: nothing is awaited
    expect(onArrival).toHaveBeenCalledWith(7, 'db-live');
  });

  test('drops the mark on the next page once nothing is left to watch; keeps it otherwise', async () => {
    for (const [state, kept] of [['returned', false], ['done', false], ['watching', true], ['open_bets', true], ['transfer_pending', true], ['failed', true]]) {
      const mw = setup(jest.fn().mockResolvedValue({ state }));
      const req = mkReq();
      run(mw, req);
      await settle();
      run(mw, req);
      expect(req.session.liveLaunchAt !== undefined).toBe(kept);
    }
  });

  test('a new launch after a finished return is reported again', async () => {
    const onArrival = jest.fn().mockResolvedValue({ state: 'done' });
    const mw = setup(onArrival);
    run(mw, mkReq());
    await settle();
    run(mw, mkReq({ session: { user: { id: 7 }, liveLaunchAt: Date.now() + 1000 } }));
    expect(onArrival).toHaveBeenCalledTimes(2);
  });

  test('at most one report per player inside the throttle window', () => {
    const onArrival = jest.fn().mockResolvedValue({ state: 'watching' });
    const mw = setup(onArrival, { throttleMs: 60000 });
    for (let i = 0; i < 20; i++) expect(run(mw, mkReq())).toHaveBeenCalledTimes(1);
    expect(onArrival).toHaveBeenCalledTimes(1);
  });

  test('does nothing without a launch, on /api, launch route or POST', () => {
    const onArrival = jest.fn();
    const mw = setup(onArrival);
    run(mw, mkReq({ session: { user: { id: 7 } } }));
    run(mw, mkReq({ path: '/api/live-casino/balance' }));
    run(mw, mkReq({ path: '/games/launch/db-live/lobby' }));
    run(mw, mkReq({ method: 'POST' }));
    expect(onArrival).not.toHaveBeenCalled();
  });

  test('errors never block the page and keep the mark', async () => {
    for (const fn of [jest.fn().mockRejectedValue(new Error('boom')), jest.fn(() => { throw new Error('boom'); })]) {
      const req = mkReq();
      expect(run(setup(fn), req)).toHaveBeenCalledTimes(1);
      await settle();
      expect(req.session.liveLaunchAt).toBeDefined();
    }
  });

  test('markLaunched sets the session flag', () => {
    const req = { session: {} };
    markLaunched(req);
    expect(typeof req.session.liveLaunchAt).toBe('number');
  });
});
