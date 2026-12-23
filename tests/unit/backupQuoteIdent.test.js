const { quoteIdent } = require('../../services/backupManager');
describe('backup identifier quoting', () => {
  test('plain identifier', () => { expect(quoteIdent('users')).toBe('"users"'); });
  test('embedded quote is doubled, cannot break out', () => {
    expect(quoteIdent('x"; DROP TABLE users; --')).toBe('"x""; DROP TABLE users; --"');
  });
});
