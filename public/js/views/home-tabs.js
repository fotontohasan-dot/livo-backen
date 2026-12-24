/* হোমের ক্যাটাগরি সারি: ডানের তীরে পরের ট্যাবগুলো; চালু ট্যাবটা আড়ালে থাকলে সামনে আনে */
(function () {
  var nav = document.getElementById('mainCatNav');
  var next = document.getElementById('mainCatNext');
  if (!nav || !next) return;
  function sync() { next.hidden = nav.scrollLeft + nav.clientWidth >= nav.scrollWidth - 8; }
  next.addEventListener('click', function () { nav.scrollBy({ left: nav.clientWidth * 0.8, behavior: 'smooth' }); });
  nav.addEventListener('scroll', sync, { passive: true });
  window.addEventListener('resize', sync);
  var on = nav.querySelector('.is-primary');
  if (on && on.offsetLeft + on.offsetWidth > nav.clientWidth) nav.scrollLeft = on.offsetLeft - 12;
  sync();
})();
