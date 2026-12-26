// শুধু পরীক্ষায় (node -r): VPN যাচাই বাইরের সার্ভিসে যায়, এখানে ঠিকানা দেখেই ফল। 10.99.* = Tor, 10.98.* = VPN, বাকি সব সাধারণ।
if (process.env.NODE_ENV === 'production' && process.env.APP_ENV !== 'staging') throw new Error('stubVpn শুধু পরীক্ষায়');
const Module = require('module');
const load = Module._load;
Module._load = function (request, parent, isMain) {
  const out = load.call(this, request, parent, isMain);
  if (!/vpnDetection$/.test(request)) return out;
  return { ...out, checkIp: async (ip) => { const tor = ip.startsWith('10.99.'), vpn = ip.startsWith('10.98.'); return { ip, isVpn: vpn, isProxy: vpn, isTor: tor, isHosting: false, riskScore: tor ? 90 : vpn ? 60 : 0, isp: null, countryCode: null }; } };
};
