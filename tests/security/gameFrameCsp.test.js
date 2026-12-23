// Provider games open in an iframe on another https domain; only the game launch page may frame them.
const helpers = require('./../helpers/app');

const cspOf = async (path) => String((await helpers.freshRequest().get(path)).headers['content-security-policy'] || '');

test('CSP frame-src allows https provider game frames, nothing else loosened', async () => {
  const csp = await cspOf('/games/launch/some-provider/some-game');
  expect(csp).toMatch(/frame-src 'self' https:/);
  expect(csp).toMatch(/object-src 'none'/);
  expect(csp).toMatch(/frame-ancestors 'self'/);
});

test.each(['/', '/login', '/games', '/admin/login', '/x?u=/games/launch/a/b'])('%s: বাইরের কোনো iframe অনুমোদিত নয়', async (path) => {
  const frame = (await cspOf(path)).match(/frame-src ([^;]*)/)[1];
  expect(new Set(frame.trim().split(/\s+/))).toEqual(new Set(["'self'"]));
});
