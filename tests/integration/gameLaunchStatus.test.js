// Popular games on the home page: only games whose last launch worked.
const { pool } = require('../../db');
const status = require('../../services/gameLaunchStatus');

const TAG = `glt${Date.now()}`;
const ids = [];

async function addGame(name, gameId, studio = 'JiLi') {
  const r = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, sub_category, is_active)
     VALUES ($1, $2, 'slots', 'scorpio', $3, $4, true) RETURNING id`,
    [`${TAG}-${gameId}`.replace(/[^a-z0-9-]/gi, '-'), name, gameId, studio]
  );
  ids.push(r.rows[0].id);
}

beforeAll(async () => {
  process.env.HOME_POPULAR_GAMES = `Super Ace ${TAG}, Fortune Gems ${TAG}, Aviator ${TAG}`;
  await addGame(`SuperAce ${TAG}`, `5:${TAG}-sa`);
  await addGame(`Fortune Gems ${TAG}`, `5:${TAG}-fg`);
  await addGame(`Aviator ${TAG}`, `12:${TAG}-av`, 'Spribe');
  await addGame(`Not Popular ${TAG}`, `5:${TAG}-np`);
});

afterAll(async () => {
  delete process.env.HOME_POPULAR_GAMES;
  await pool.query('DELETE FROM game_launch_status WHERE provider_game_id LIKE $1', [`%${TAG}%`]);
  await pool.query('DELETE FROM games WHERE id = ANY($1::int[])', [ids]);
});

test('popular list matches names loosely, keeps list order, skips other games', async () => {
  const list = await status.popularGames();
  expect(list.map((g) => g.provider_game_id)).toEqual([`5:${TAG}-sa`, `5:${TAG}-fg`, `12:${TAG}-av`]);
  expect(list.every((g) => g.ok === null)).toBe(true);
});

test('admin check records each game; a failed launch keeps the provider reason', async () => {
  const api = {
    createPlayer: async () => ({}),
    launchGame: async (uid, { gameCode }) => {
      if (gameCode.endsWith('-fg')) { const e = new Error('x'); e.providerMessage = 'game not available for BDT'; throw e; }
      return 'https://game.example/play';
    }
  };
  const config = { readConfig: () => ({}), isConfigured: () => true };
  const out = await status.checkPopular(1, { api, config, pauseMs: 0 });
  expect(out).toMatchObject({ checked: 3, ok: 2 });
  expect(out.failed).toEqual([{ name: `Fortune Gems ${TAG}`, studio: 'JiLi', error: 'game not available for BDT' }]);
  const byId = Object.fromEntries((await status.popularGames()).map((g) => [g.provider_game_id, g]));
  expect(byId[`5:${TAG}-sa`].ok).toBe(true);
  expect(byId[`5:${TAG}-fg`]).toMatchObject({ ok: false, error: 'game not available for BDT' });
});

test('a later real launch overrides the last result', async () => {
  await status.record('scorpio', `5:${TAG}-fg`, true);
  const g = (await status.popularGames()).find((x) => x.provider_game_id === `5:${TAG}-fg`);
  expect(g).toMatchObject({ ok: true, error: null });
});

test('ডিফল্ট জনপ্রিয় তালিকা স্টুডিও পালা করে সাজানো, JILI-সহ', () => {
  expect(status.roundRobin([['a1', 'a2', 'a3'], ['b1'], ['c1', 'c2']])).toEqual(['a1', 'b1', 'c1', 'a2', 'c2', 'a3']);
  const top = status.DEFAULT_POPULAR.slice(0, 6);
  expect(top).toEqual(['Super Ace', 'Fortune Tiger', 'Aviator', 'Gates of Olympus', 'Hot Hot Fruit', 'Wanted Dead or a Wild']);
});
