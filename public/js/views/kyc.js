// views/kyc.ejs — একবার জমা দিলে বোতাম বন্ধ হয়, যাতে দুবার চাপে দুটো অনুরোধ না যায়।
document.addEventListener('DOMContentLoaded', function () {
  document.querySelectorAll('[data-kyc-form]').forEach(function (form) {
    form.addEventListener('submit', function () {
      var btn = document.getElementById('submitBtn');
      if (btn) btn.disabled = true;
    });
  });
});
