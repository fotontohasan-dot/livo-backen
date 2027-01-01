# ইমেইল পাঠানোর ব্যবস্থা

Render-এর env দিয়ে সেবা বাছা হয়। চাবি শুধু Render-এ বসান, কোথাও লিখবেন না বা চ্যাটে দেবেন না।

| `EMAIL_API` | লাগে | মন্তব্য |
|---|---|---|
| `google` | `EMAIL_API_URL`, `EMAIL_API_KEY` | নিজের Gmail থেকে, ফ্রি; সাধারণ Gmail-এ দিনে ১০০ জন |
| `brevo` | `EMAIL_API_KEY` (বা আগের `BREVO_API_KEY`), `MAIL_FROM` | |
| `resend` | `EMAIL_API_KEY`, `MAIL_FROM` | ডোমেইন যাচাই করা লাগে |
| `sendgrid` | `EMAIL_API_KEY`, `MAIL_FROM` | প্রেরক যাচাই করা লাগে |
| (খালি) | | আগের মতো: `BREVO_API_KEY`, নইলে SMTP |

Render-এর ফ্রি সার্ভার থেকে SMTP (২৫, ৪৬৫, ৫৮৭) বন্ধ, সেখানে API-ই দরকার। Paid সার্ভারে ৪৬৫ ও ৫৮৭ খোলে; তখন Gmail SMTP আলাদা কোড বা deploy ছাড়াই চলে।

## Gmail SMTP (paid সার্ভার)
`SMTP_HOST=smtp.gmail.com`, `SMTP_PORT=587`, `SMTP_USER` ও `MAIL_FROM` = নিজের Gmail, `SMTP_PASS` = Google-এর ১৬ অক্ষরের App Password (সাধারণ পাসওয়ার্ড চলে না)। `EMAIL_API` ও `BREVO_API_KEY` খালি থাকবে, নইলে সেগুলোই আগে ধরে।

## পাসওয়ার্ড রিসেট লিংক
শুধু যাচাই করা ইমেইলে যায়। লিংক ১৫ মিনিট ও একবার চলে, ডাটাবেসে শুধু hash থাকে। এক অ্যাকাউন্টে ঘণ্টায় ৩টার বেশি মেইল নয়। খাতায় `PASSWORD_RESET_REQUESTED`, না গেলে `PASSWORD_RESET_REFUSED` ও কারণ। পরীক্ষা: `npm run test:hard -- reset`।

## Google (নিজের Gmail)
1. https://script.google.com → **New project** → ভেতরের সব মুছে নিচের কোড বসান।
2. বাঁয়ে **Project Settings** → **Script Properties** → `KEY` নামে একটা লম্বা এলোমেলো মান (৪০+ অক্ষর)।
3. **Deploy → New deployment → Web app**। Execute as: **Me**; Who has access: **Anyone**। অনুমতি দিন।
4. পাওয়া ঠিকানা (`https://script.google.com/macros/s/…/exec`) Render-এ `EMAIL_API_URL`-এ, ওই `KEY` `EMAIL_API_KEY`-তে, আর `EMAIL_API` = `google`।

```js
function doPost(e) {
  const say = (v) => ContentService.createTextOutput(JSON.stringify(v)).setMimeType(ContentService.MimeType.JSON);
  try {
    const m = JSON.parse(e.postData.contents);
    const key = PropertiesService.getScriptProperties().getProperty('KEY');
    if (!key || key.length < 32 || m.key !== key) return say({ ok: false, error: 'key' });
    MailApp.sendEmail({ to: m.to, subject: m.subject, htmlBody: m.html, name: m.name || 'BET420' });
    return say({ ok: true });
  } catch (err) {
    return say({ ok: false, error: String(err).slice(0, 200) });
  }
}
```

## বসানোর পরে
1. Render-এ **Save and deploy**।
2. অ্যাডমিন → **Integrations**: `email` আগে অনেকবার ব্যর্থ হয়ে থেমে থাকলে **Resume** চাপুন।
3. অ্যাডমিন থেকে একটা টেস্ট ইমেইল নিজের ঠিকানায় পাঠান; Inbox ও Spam দুটোই দেখুন।

ইমেইল না গেলে কিউ আবার চেষ্টা করে। নিরাপত্তার সতর্কবার্তা আগে Telegram-এ, না নিলে সুপার অ্যাডমিনের ইমেইলে। পরীক্ষা: `npm run test:hard -- outside`।
