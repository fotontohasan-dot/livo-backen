// utils/stripHtmlComments.js
// ---------------------------------------------------------------------------
// রেন্ডার করা HTML থেকে `<!-- … -->` ডেভেলপার-কমেন্ট সরায়।
//
// কেন: ৭০টার বেশি EJS ভিউতে HTML কমেন্টে সাইটের গঠন, ফিচারের ইতিহাস, কোন
// সেকশন কোথা থেকে আসে — এসব বাংলায় লেখা আছে। HTML কমেন্ট ব্রাউজারে যায়, তাই
// "View Source" করলেই যে কেউ পড়তে পারত। প্রোডাকশনে এগুলো পাঠানো হয় না।
//
// <script>, <style>, <textarea>, <pre> ব্লকের ভেতরের কিছুই ছোঁয়া হয় না (সেখানে
// `<!--` স্ট্রিং/কনটেন্টের অংশ হতে পারে)। IE কন্ডিশনাল কমেন্ট (`<!--[if`) রাখা হয়।
// ---------------------------------------------------------------------------

// বাম থেকে ডানে যেটা আগে আসে — কমেন্ট নাকি সুরক্ষিত ব্লক — সেটাই ধরা হয়। ফলে
// কমেন্টের ভেতরের <script> বা <script>-এর ভেতরের `<!--` দুটোই সঠিকভাবে সামলানো যায়।
const TOKEN_RE = /<!--[\s\S]*?-->|<(script|style|textarea|pre)\b[\s\S]*?<\/\1\s*>/gi;
const CONDITIONAL_RE = /^<!--\s*\[(if|endif)|^<!--<!/i;

function stripHtmlComments(html) {
  if (typeof html !== 'string' || html.indexOf('<!--') === -1) return html;
  let out = html;
  let prev;
  do {
    prev = out;
    out = out.replace(TOKEN_RE, (token, protectedTag) => {
      if (protectedTag) return token;
      if (CONDITIONAL_RE.test(token)) return token;
      return '';
    });
  } while (out !== prev);
  return out;
}

module.exports = { stripHtmlComments };
