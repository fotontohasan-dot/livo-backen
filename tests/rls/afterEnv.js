// সীমিত ইউজারের কোনো কোয়েরি policy বা অনুমতিতে আটকালে সেই টেস্ট ব্যর্থ, অ্যাপ ভুলটা গিলে ফেললেও
globalThis.__rlsDenied ??= [];
afterEach(() => {
  const list = [...new Set(globalThis.__rlsDenied.splice(0))];
  if (list.length) throw new Error(`ডাটাবেস আটকেছে (RLS/অনুমতি):\n${list.join('\n')}`);
});
