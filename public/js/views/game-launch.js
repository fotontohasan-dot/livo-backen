// views/games/launch-confirm.ejs — নিজের সাইটের লিংক থেকে এলে (সার্ভার data-auto দেয়) ফর্ম নিজেই জমা হয়।
(function () {
  var form = document.getElementById('launch-form');
  if (form && form.getAttribute('data-auto') === '1') form.submit();
})();
