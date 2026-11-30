// ধাপ ৬(ক): ফ্রি বেট অ্যালার্টের বার্তা: "ডিপোজিট অনুমোদন হয়েছে" নেই; গণনা "শেষ অ্যালার্টের পর"; টাকার লজিক/গণনা অপরিবর্তিত
const alert = require('../services/freebetAlert');

describe('freebetAlert বার্তার শব্দ', () => {
  beforeEach(() => alert._resetForTest());

  test('বার্তায় "ডিপোজিট অনুমোদন হয়েছে" নেই; নতুন বাক্য আছে', () => {
    const sent = [];
    alert.recordFreeBetGrantFailure(42, { now: 1000, notify: async (m) => { sent.push(m); } });
    return Promise.resolve().then(() => Promise.resolve()).then(() => {
      expect(sent.length).toBe(1);
      expect(sent[0]).not.toContain('ডিপোজিট অনুমোদন হয়েছে');
      expect(sent[0]).toContain('ফ্রি বেট দেওয়া যায়নি; ডিপোজিটের অবস্থা যাচাই করুন');
      expect(sent[0]).toContain('ফ্রি বেট দিতে ব্যর্থ');
      expect(sent[0]).toContain('ইউজার আইডি: 42');
    });
  });

  test('"এই ঘণ্টায় মোট ব্যর্থতা" বদলে "শেষ অ্যালার্টের পর মোট ব্যর্থতা"; সংখ্যা আগের মতোই (শেষ অ্যালার্টের পর জমা)', async () => {
    const sent = [];
    const notify = async (m) => { sent.push(m); };
    alert.recordFreeBetGrantFailure(1, { now: 0 + 1, notify });                      // প্রথমটায় অ্যালার্ট, গণনা ১
    alert.recordFreeBetGrantFailure(2, { now: 1000, notify });                       // ঘণ্টার ভেতরে: শুধু গণনা
    alert.recordFreeBetGrantFailure(3, { now: 2000, notify });                       // ঘণ্টার ভেতরে: শুধু গণনা
    const r = alert.recordFreeBetGrantFailure(4, { now: 1 + alert.ALERT_INTERVAL_MS, notify }); // ঘণ্টা পর: অ্যালার্ট, গণনা ৩
    await new Promise((res) => setImmediate(res));
    expect(r).toEqual({ counted: true, alerted: true });
    expect(sent.length).toBe(2);
    sent.forEach((m) => { expect(m).not.toContain('এই ঘণ্টায় মোট ব্যর্থতা'); expect(m).toContain('শেষ অ্যালার্টের পর মোট ব্যর্থতা'); });
    expect(sent[0]).toContain('শেষ অ্যালার্টের পর মোট ব্যর্থতা: 1');
    expect(sent[1]).toContain('শেষ অ্যালার্টের পর মোট ব্যর্থতা: 3');
    expect(alert.getFreeBetFailureCount()).toBe(4); // মোট গণনা অপরিবর্তিত
  });

  test('notify ব্যর্থ হলেও throw করে না', () => {
    expect(() => alert.recordFreeBetGrantFailure(5, { now: 1, notify: async () => { throw new Error('x'); } })).not.toThrow();
  });
});
