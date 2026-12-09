// public/js/admin-theme-init.js
// <head>-এ, CSS-এর আগে, ব্লকিং হিসেবে লোড হয় — যাতে লাইট থিম বেছে নেওয়া
// অ্যাডমিন পেজ খোলার সময় এক ঝলক ডার্ক দেখতে না পান (FOUC)। ইনলাইন <script>
// CSP-তে নিষিদ্ধ, তাই আলাদা ছোট ফাইল।
(function () {
  var root = document.documentElement;
  var theme = 'dark';
  var mini = false;
  try {
    theme = localStorage.getItem('bet420AdminTheme') === 'light' ? 'light' : 'dark';
    mini = localStorage.getItem('bet420AdminSidebarMini') === '1';
  } catch (e) { /* private mode — ডিফল্ট */ }
  root.setAttribute('data-theme', theme);
  if (mini) root.classList.add('adm-sidebar-mini');
})();
