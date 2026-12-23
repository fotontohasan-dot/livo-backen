const { extractText } = require('../../telegram-bot');

describe('telegram-bot: model response text extraction (P1-06)', () => {
  test('joins text blocks and ignores non-text blocks', () => {
    expect(extractText({ content: [{ type: 'thinking' }, { type: 'text', text: 'hi' }] })).toBe('hi');
    expect(extractText({ content: [{ type: 'text', text: 'a' }, { type: 'text', text: 'b' }] })).toBe('a\nb');
  });

  test('returns empty string instead of throwing on missing/odd content', () => {
    expect(extractText({})).toBe('');
    expect(extractText({ content: [] })).toBe('');
    expect(extractText({ content: [{ type: 'tool_use' }] })).toBe('');
    expect(extractText(null)).toBe('');
  });
});
