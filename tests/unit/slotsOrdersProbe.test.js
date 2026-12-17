// DB Slots বেট-রেকর্ড প্রোব: উত্তরের গঠন ঠিকভাবে বর্ণনা করে (কোন ঘরে রেকর্ড, কোন ফিল্ড)
const { describeShape } = require('../../routes/dbGamingAdmin');

describe('describeShape', () => {
  test('data.list-এ রেকর্ড', () => {
    const s = describeShape({ list: [{ betId: 1, betAmount: 10 }], total: 1 });
    expect(s.recordsIn).toBe('list');
    expect(s.recordFields).toEqual(['betId', 'betAmount']);
    expect(s.keys).toEqual({ list: 'array(1)', total: 'number' });
  });
  test('অন্য নামের ঘরে রেকর্ড (যেমন records) — সেটাই দেখায়', () => {
    const s = describeShape({ records: [{ id: 'a' }], total: 1, list: [] });
    expect(s.recordsIn).toBe('records');
    expect(s.keys.list).toBe('array(0)');
  });
  test('সরাসরি অ্যারে বা খালি/null', () => {
    expect(describeShape([{ x: 1 }]).recordFields).toEqual(['x']);
    expect(describeShape(null)).toEqual({ type: 'null' });
    expect(describeShape({ list: [], total: 0 }).recordsIn).toBeUndefined();
  });
});
