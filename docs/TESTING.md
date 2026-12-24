# টেস্ট চালানো

| কী | কমান্ড |
|---|---|
| একটা ফাইল | `npx jest --coverage=false tests/<ফাইল>` |
| পুরো টেস্ট, ৪ ভাগে একসাথে | `npm run test:shards` |
| পুরো টেস্ট, সারি-ভিত্তিক সুরক্ষা (RLS) চালু রেখে | `RLS=1 npm run test:shards` |
| RLS চালু রেখে একটা ফাইল | `npm run test:rls -- --runTestsByPath tests/<ফাইল>` |
| ব্রাউজার (E2E) | `npm run test:e2e` |

দরকার: লোকাল PostgreSQL ১৬ (`postgres:postgres@localhost:5432`) আর `redis-server`।

## প্রতিটা ভাগের আলাদা Redis ও ডাটাবেস

একসাথে একাধিক ভাগ চালালে **প্রতিটা ভাগকে নিজের Redis সার্ভার ও নিজের ডাটাবেস দিতে হবে**।
`npm run test:shards` এটা নিজেই করে: Redis পোর্ট 6401 থেকে 6404, ডাটাবেস `livo_shard_1` থেকে `livo_shard_4`
(প্রতিবার নতুন বানানো হয়)।

- একই Redis-এ আলাদা নম্বর (`/1`, `/2`) যথেষ্ট নয়। Socket.IO-র সংকেত Redis pub/sub দিয়ে যায়, আর pub/sub
  নম্বর মানে না — এক ভাগের লাইভ সংকেত অন্য ভাগের টেস্টে ঢুকে যায়।
- একই ডাটাবেস ভাগ করলে এক ভাগের ডেটা অন্য ভাগের গণনা বদলে দেয়।

CI-তে প্রতিটা ভাগের Redis ও PostgreSQL আগে থেকেই আলাদা (`.github/workflows/node.js.yml`)।
টেস্ট ফেল করলে কারণ বের করুন; টেস্ট মুছবেন না বা শিথিল করবেন না।
