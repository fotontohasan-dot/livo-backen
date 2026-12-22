const { liveCasinoAutoSweep, markLaunched } = require('../middleware/liveCasinoAutoSweep');

function run(mw, req) {
  return new Promise((resolve) => mw(req, {}, resolve));
}
const mkReq = (over = {}) => ({
  method: 'GET', path: '/profile', get: () => 'text/html',
  session: { user: { id: 7 }, liveLaunchAt: Date.now() }, ...over
});

describe('liveCasinoAutoSweep', () => {
  test('sweeps on an HTML page after a launch and clears the flag', async () => {
    const sweep = jest.fn().mockResolvedValue({ swept: 0 });
    const req = mkReq();
    await run(liveCasinoAutoSweep({ getService: () => ({ sweep }) }), req);
    expect(sweep).toHaveBeenCalledWith(req.session.user);
    expect(req.session.liveLaunchAt).toBeUndefined();
  });

  test('keeps the flag when the transfer is not settled yet', async () => {
    const sweep = jest.fn().mockResolvedValue({ swept: 5, transfer: { status: 'pending' } });
    const req = mkReq();
    await run(liveCasinoAutoSweep({ getService: () => ({ sweep }) }), req);
    expect(req.session.liveLaunchAt).toBeDefined();
  });

  test('does nothing without a launch, on /api, launch route or POST', async () => {
    const sweep = jest.fn();
    const mw = liveCasinoAutoSweep({ getService: () => ({ sweep }) });
    await run(mw, mkReq({ session: { user: { id: 7 } } }));
    await run(mw, mkReq({ path: '/api/live-casino/balance' }));
    await run(mw, mkReq({ path: '/games/launch/db-live/lobby' }));
    await run(mw, mkReq({ method: 'POST' }));
    expect(sweep).not.toHaveBeenCalled();
  });

  test('errors never block the page and keep the flag', async () => {
    const sweep = jest.fn().mockRejectedValue(new Error('boom'));
    const req = mkReq();
    await run(liveCasinoAutoSweep({ getService: () => ({ sweep }) }), req);
    expect(req.session.liveLaunchAt).toBeDefined();
  });

  test('markLaunched sets the session flag', () => {
    const req = { session: {} };
    markLaunched(req);
    expect(typeof req.session.liveLaunchAt).toBe('number');
  });
});
