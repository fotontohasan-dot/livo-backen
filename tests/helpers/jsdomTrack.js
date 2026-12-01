// jsdom ৩১-এর focusFixup টাইমার window বন্ধ না করলে টেস্ট শেষ হওয়ার পরেও চলে এবং
// অন্য সুইটে "Cannot read properties of undefined (reading 'namespaces')" ছুড়ে (ফ্লেকি CI)।
// তাই এই হেল্পার দিয়ে তৈরি প্রতিটি JSDOM টেস্ট ফাইলের শেষে window.close() করে।
const { JSDOM: BaseJSDOM } = require('jsdom');

const open = new Set();

class JSDOM extends BaseJSDOM {
  constructor(...args) {
    super(...args);
    open.add(this);
  }
}

afterAll(() => {
  for (const dom of open) {
    try { dom.window.close(); } catch (_) { /* ইতিমধ্যে বন্ধ */ }
  }
  open.clear();
});

module.exports = { JSDOM };
