// QuickJS-এ Intl নেই। পাতায় ব্যবহৃত ভাষা ও রূপগুলো Node-এর মতোই লেখা (tests/parity/intl.js মিলিয়ে দেখে)।
(function () {
  const DIGITS = '০১২৩৪৫৬৭৮৯';
  const EN = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  const EN_DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
  const BN = ['জানুয়ারি', 'ফেব্রুয়ারি', 'মার্চ', 'এপ্রিল', 'মে', 'জুন', 'জুলাই', 'আগস্ট', 'সেপ্টেম্বর', 'অক্টোবর', 'নভেম্বর', 'ডিসেম্বর'];
  const BN_SHORT = ['জানু', 'ফেব', 'মার্চ', 'এপ্রি', 'মে', 'জুন', 'জুল', 'আগ', 'সেপ', 'অক্টো', 'নভে', 'ডিসে'];
  const BN_DAYS = ['রবিবার', 'সোমবার', 'মঙ্গলবার', 'বুধবার', 'বৃহস্পতিবার', 'শুক্রবার', 'শনিবার'];
  const LOCALES = ['en-US', 'en-GB', 'en-IN', 'en-CA', 'bn-BD'];
  const pick = (l) => {
    const name = l === undefined ? 'en-US' : l;
    if (!LOCALES.includes(name)) throw new Error('intl: ' + name);
    return name;
  };
  const bangla = (s, l) => (l === 'bn-BD' ? s.replace(/\d/g, (d) => DIGITS[d]) : s);

  // সংখ্যার সবচেয়ে ছোট দশমিক রূপ → [ঋণাত্মক, পূর্ণ অংশ, ভগ্নাংশ]
  function plain(n) {
    const neg = n < 0 || Object.is(n, -0);
    let [digits, exp] = Math.abs(n).toExponential().split('e');
    digits = digits.replace('.', '');
    const point = Number(exp) + 1;
    if (point <= 0) return [neg, '0', '0'.repeat(-point) + digits];
    return [neg, digits.slice(0, point).padEnd(point, '0'), digits.slice(point)];
  }
  function round(whole, frac, max) {
    if (frac.length <= max) return [whole, frac];
    const up = frac[max] >= '5';
    let all = BigInt(whole + frac.slice(0, max));
    if (up) all += 1n;
    const s = all.toString().padStart(max + 1, '0');
    return [s.slice(0, s.length - max), s.slice(s.length - max)];
  }
  Number.prototype.toLocaleString = function (locale, o) {
    const n = Number(this), l = pick(locale), opt = o || {};
    for (const k of Object.keys(opt)) if (!['minimumFractionDigits', 'maximumFractionDigits'].includes(k)) throw new Error('intl: ' + k);
    if (Number.isNaN(n)) return 'NaN';
    const min = opt.minimumFractionDigits === undefined ? Math.min(0, opt.maximumFractionDigits === undefined ? 0 : opt.maximumFractionDigits) : opt.minimumFractionDigits;
    const max = opt.maximumFractionDigits === undefined ? Math.max(3, min) : opt.maximumFractionDigits;
    if (!Number.isFinite(n)) return (n < 0 ? '-' : '') + '∞';
    let [neg, whole, frac] = plain(n);
    [whole, frac] = round(whole, frac, max);
    whole = whole.replace(/^0+(?=\d)/, '');
    frac = frac.replace(/0+$/, '').padEnd(min, '0');
    const lakh = l === 'en-IN' || l === 'bn-BD';
    whole = lakh && whole.length > 3 ? whole.slice(0, -3).replace(/\B(?=(\d{2})+$)/g, ',') + ',' + whole.slice(-3) : whole.replace(/\B(?=(\d{3})+$)/g, ',');
    return bangla((neg ? '-' : '') + whole + (frac ? '.' + frac : ''), l);
  };

  const ZONES = { UTC: 0, 'Asia/Dhaka': 6 };
  const two = (n) => String(n).padStart(2, '0');
  function format(date, locale, o, wantDate, wantTime) {
    if (Number.isNaN(date.getTime())) return 'Invalid Date';
    const l = pick(locale); let opt = { ...(o || {}) };
    const zone = opt.timeZone === undefined ? 'UTC' : opt.timeZone; delete opt.timeZone;
    if (!(zone in ZONES)) throw new Error('intl: ' + zone);
    const d = new Date(date.getTime() + ZONES[zone] * 3600000);
    let hour12 = opt.hour12; delete opt.hour12;
    if (opt.dateStyle || opt.timeStyle) {
      if (l !== 'en-GB' || opt.dateStyle !== 'medium' || opt.timeStyle !== 'short' || Object.keys(opt).length !== 2) throw new Error('intl: style');
      opt = { year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' };
    }
    const has = (list) => list.some((k) => opt[k] !== undefined);
    const anyDate = has(['weekday', 'year', 'month', 'day']), anyTime = has(['hour', 'minute', 'second']);
    if ((wantDate && !wantTime && !anyDate) || (wantDate && wantTime && !anyDate && !anyTime)) Object.assign(opt, { year: 'numeric', month: 'numeric', day: 'numeric' });
    if ((wantTime && !wantDate && !anyTime) || (wantDate && wantTime && !anyDate && !anyTime)) Object.assign(opt, { hour: l === 'en-GB' ? '2-digit' : 'numeric', minute: '2-digit', second: '2-digit' });
    for (const k of Object.keys(opt)) if (opt[k] !== undefined && !['weekday', 'year', 'month', 'day', 'hour', 'minute', 'second'].includes(k)) throw new Error('intl: ' + k);
    const en = l !== 'bn-BD', gb = l === 'en-GB', y = String(d.getUTCFullYear()), m = d.getUTCMonth(), day = d.getUTCDate();
    if (opt.year && opt.year !== 'numeric') throw new Error('intl: year');
    if (opt.weekday && opt.weekday !== 'long') throw new Error('intl: weekday');
    const dd = opt.day && (opt.day === '2-digit' ? two(day) : String(day));
    let out = '';
    if (opt.month === 'numeric') {
      if (!opt.year || !opt.day || opt.day !== 'numeric' || opt.weekday) throw new Error('intl: date');
      out = l === 'en-US' ? `${m + 1}/${day}/${y}` : l === 'en-CA' ? `${y}-${two(m + 1)}-${two(day)}` : gb ? `${two(day)}/${two(m + 1)}/${y}` : en ? `${day}/${m + 1}/${y}` : `${day}/${m + 1}/${y}`;
    } else if (opt.month) {
      if (!['short', 'long'].includes(opt.month) || l === 'en-IN' || l === 'en-CA' || (opt.weekday && (opt.month !== 'long' || !opt.year || !opt.day || l === 'en-US'))) throw new Error('intl: date');
      const long = opt.month === 'long';
      const name = !en ? (long ? BN : BN_SHORT)[m] : long ? EN[m] : gb && m === 8 ? 'Sept' : EN[m].slice(0, 3);
      if (!opt.day) { if (opt.year || !en && !long) throw new Error('intl: date'); out = name; }
      else if (l === 'en-US') out = `${name} ${dd}${opt.year ? `, ${y}` : ''}`;
      else if (gb) out = `${opt.weekday ? `${EN_DAYS[d.getUTCDay()]}, ` : ''}${dd} ${name}${opt.year ? ` ${y}` : ''}`;
      else out = `${opt.weekday ? `${BN_DAYS[d.getUTCDay()]}, ` : ''}${dd} ${name}${opt.year ? `, ${y}` : ''}`;
    } else if (has(['weekday', 'year', 'day'])) throw new Error('intl: date');
    let time = '';
    if (opt.hour) {
      const h = d.getUTCHours();
      if (hour12 === false && !opt.minute && l === 'en-US') time = two(h);
      else {
        if (hour12 !== undefined || !opt.minute) throw new Error('intl: time');
        const twelve = !gb; const hh = twelve ? h % 12 || 12 : h;
        time = `${opt.hour === '2-digit' ? two(hh) : hh}:${two(d.getUTCMinutes())}${opt.second ? `:${two(d.getUTCSeconds())}` : ''}${twelve ? (l === 'en-US' || !en ? (h < 12 ? ' AM' : ' PM') : (h < 12 ? ' am' : ' pm')) : ''}`;
      }
    } else if (opt.minute || opt.second) throw new Error('intl: time');
    return bangla([out, time].filter(Boolean).join(', '), l);
  }
  const dateText = Date.prototype.toString;
  Date.prototype.toString = function () { return dateText.call(this).replace(/\+0000$/, '+0000 (Coordinated Universal Time)'); };
  Date.prototype.toLocaleString = function (l, o) { return format(this, l, o, true, true); };
  Date.prototype.toLocaleDateString = function (l, o) { return format(this, l, o, true, false); };
  Date.prototype.toLocaleTimeString = function (l, o) { return format(this, l, o, false, true); };
})();
