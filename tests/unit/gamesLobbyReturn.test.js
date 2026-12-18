// গেম থেকে ফেরার ঠিকানা — শুধু একই সাইটের path+query, লঞ্চ-পথ নয়, open redirect নয়
const { lobbyReturnFrom } = require('../../routes/games');

test('একই সাইটের পাতা (ফিল্টারসহ) মনে রাখে', () => {
  expect(lobbyReturnFrom('https://bet420.net/?provider=db-live#allGames', 'bet420.net')).toBe('/?provider=db-live');
  expect(lobbyReturnFrom('https://bet420.net/?tab=slots&brand=JILI', 'bet420.net')).toBe('/?tab=slots&brand=JILI');
});

test('অন্য সাইট, লঞ্চ-পথ, ফাঁকা বা অবৈধ হলে কিছু রাখে না', () => {
  expect(lobbyReturnFrom('https://evil.example/?x=1', 'bet420.net')).toBeNull();
  expect(lobbyReturnFrom('https://bet420.net/games/launch/scorpio/1:2', 'bet420.net')).toBeNull();
  expect(lobbyReturnFrom('', 'bet420.net')).toBeNull();
  expect(lobbyReturnFrom('not a url', 'bet420.net')).toBeNull();
  expect(lobbyReturnFrom('javascript:alert(1)', 'bet420.net')).toBeNull();
});
