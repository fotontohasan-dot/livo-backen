'use strict';
// গেম-কার্ডের ছবির লিংক: শুধু নিরাপদ https; কিছু ডাউনলোড/সংরক্ষণ নয়।
jest.mock('../../db', () => ({ pool: { query: jest.fn() } }));
const { safeImageUrl } = require('../../services/casinoGameSync');

describe('safeImageUrl', () => {
  test('সাধারণ https লিংক যেমন আছে', () => {
    expect(safeImageUrl('https://cdn.example-provider.com/g/1812.png')).toBe('https://cdn.example-provider.com/g/1812.png');
  });
  test('http ও //host https হয়ে যায়', () => {
    expect(safeImageUrl('http://img.example.com/a.jpg')).toBe('https://img.example.com/a.jpg');
    expect(safeImageUrl('//img.example.com/a.jpg')).toBe('https://img.example.com/a.jpg');
  });
  test.each([
    'javascript:alert(1)', 'data:image/svg+xml;base64,AAAA', 'ftp://x.example.com/a.png',
    'https://user:pass@example.com/a.png', 'https://localhost/a.png', 'https://127.0.0.1/a.png',
    'https://10.0.0.5/a.png', 'https://192.168.1.2/a.png', 'https://intranet.internal/a.png',
    'https://example.com/a b.png', 'https://example.com/a".png', 'https://example.com/<x>.png',
    `https://example.com/${'a'.repeat(600)}.png`, '', null, undefined, 42
  ])('অনিরাপদ/ভুল লিংক বাদ: %s', (v) => {
    expect(safeImageUrl(v)).toBeNull();
  });
});
