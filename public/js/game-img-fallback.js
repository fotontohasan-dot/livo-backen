// ছবি লোড না হলে (404/ব্লক/ভুল লিংক) ক্যাটাগরি-আর্ট বসায় ও নাম ওপরে দেখায়। শুধু ডিসপ্লে — কিছু সংরক্ষণ হয় না।
(function () {
  function swap(img) {
    if (!img || img.tagName !== 'IMG') return;
    var art = img.getAttribute('data-fallback');
    if (!art || !/^\/(?![/\\])/.test(art) || img.getAttribute('src') === art) return;
    img.src = '/' + art.slice(1).replace(/[<>"']/g, encodeURIComponent);
    if (img.parentElement) img.parentElement.classList.add('noimg');
  }
  document.addEventListener('error', function (e) { swap(e.target); }, true);
  // স্ক্রিপ্ট চলার আগেই যে ছবি ফেল করেছে
  document.querySelectorAll('img[data-fallback]').forEach(function (img) {
    if (img.complete && !img.naturalWidth) swap(img);
  });
})();
