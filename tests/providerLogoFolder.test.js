// Scorpio stores studio logos in the "providers" media folder (services/casinoProviders/scorpio.js
// storeLogo). The media store must accept that folder and serve its keys.
const media = require('../services/mediaStore');

test('providers is a public media folder', () => {
  expect(media.FOLDERS).toContain('providers');
  expect(media.PRIVATE_FOLDERS).not.toContain('providers');
});

test('a provider logo key is valid and maps back from its URL', () => {
  expect(media.keyFromUrl('/media/providers/scorpio-12.png')).toBe('providers/scorpio-12.png');
  expect(media.keyFromUrl('/media/providers/../chat/x.png')).toBeNull();
});
