function redactUrl(raw) {
  let s = String(raw || '');
  s = s.split('?')[0].split('#')[0];
  s = s.replace(/\/(reset-password|verify-email|tickets\/verify|ag|p)\/[^/]+/g, '/$1/[redacted]');
  s = s.replace(/\/[A-Fa-f0-9]{32,}(?=\/|$)/g, '/[redacted]');
  return s.slice(0, 300);
}
module.exports = { redactUrl };
