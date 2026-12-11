// views/admin/chat.ejs-এর আচরণ। আগে একটা ইনলাইন <script> ব্লক আর ৬টা
// ইনলাইন onclick হ্যান্ডলার ছিল।
//
// স্ক্রিপ্টের ভেতরের XSS ও URL-স্কিম সুরক্ষা (escapeHtml, safeMediaUrl)
// হুবহু অপরিবর্তিত রাখা হয়েছে — চ্যাটের message, username ও file_url
// তিনটাই ইউজার-নিয়ন্ত্রিত, আর এই পেজটা অ্যাডমিনের সেশনে চলে।
//
// একমাত্র সার্ভার-সাইড মান (admin id) এখন একটা
// <script type="application/json"> ব্লক থেকে আসে।
//
// docs/CSP.md, ধাপ ২।

(function () {
  'use strict';
// লেখা ইউজারের ভাষায় — লেআউটের #admin-js-i18n (AdminUI.t)
function T(k, v) { return window.AdminUI ? window.AdminUI.t(k, v) : k; }

  var adminId = null;
  var statusLabels = {};

  function readJsonBlock(id) {
    var el = document.getElementById(id);
    if (!el) return null;
    try { return JSON.parse(el.textContent); } catch (e) { return null; }
  }

  const socket = window.livoSocket();

  let currentUserId = null;
  let currentSupportStatus = null;
  let selectedFile = null;
  let selectedFileType = null;
  let seenByCurrentUser = false;

  // লাইভ সাপোর্টের status লেবেল/ব্যাজ রং।
  // নতুন কিছু নয় — বিদ্যমান users.support_status মান অনুযায়ী শুধু প্রদর্শন।
  const STATUS_LABEL_KEY = {
    ai: 'admin_chat_status_ai',
    waiting: 'admin_chat_status_waiting',
    connected: 'admin_chat_status_connected',
    resolved: 'admin_chat_status_resolved'
  };
  const STATUS_BADGE_CLASS = {
    ai: 'u-bg-elevated u-text-1',
    waiting: 'u-bg-warning-soft u-warning',
    connected: 'u-bg-success-soft u-success',
    resolved: 'u-bg-brand-soft u-brand'
  };
  function statusLabel(status) {
    const key = STATUS_LABEL_KEY[status] || STATUS_LABEL_KEY.ai;
    return (statusLabels && statusLabels[key]) || status || '';
  }

  // ===== নিরাপত্তা: স্টোরড XSS প্রতিরোধ =====
  // চ্যাটের message, username এবং file_url — তিনটাই সম্পূর্ণ ইউজার-নিয়ন্ত্রিত মান,
  // অথচ আগে এগুলো সরাসরি innerHTML টেমপ্লেটে বসানো হতো। ফলে একজন সাধারণ ইউজার
  // `<img src=x onerror=...>` জাতীয় মেসেজ পাঠিয়ে অ্যাডমিন যখন চ্যাট খুলত তখনই
  // অ্যাডমিনের সেশনে JavaScript চালাতে পারত (সেশন হাইজ্যাক)। অন্য অ্যাডমিন ভিউগুলোর
  // (audit-logs, withdrawals ইত্যাদি) মতো একই escapeHtml কনভেনশন এখানেও ব্যবহার হচ্ছে।
  // তালিকার সময়: আজ হলে ঘণ্টা:মিনিট, গতকাল হলে "গতকাল", তার আগে তারিখ
  function listTime(ts) {
      if (!ts) return '';
      const d = new Date(ts);
      if (isNaN(d)) return '';
      const now = new Date();
      const day = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
      const diff = Math.round((day(now) - day(d)) / 86400000);
      if (diff === 0) return d.toLocaleTimeString('bn-BD', { hour: '2-digit', minute: '2-digit' });
      if (diff === 1) return T('ajs_chat_yesterday');
      return d.toLocaleDateString('bn-BD', { day: 'numeric', month: 'short' });
  }

  function escapeHtml(str) {
    return String(str == null ? '' : str)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  // file_url-ও ইউজার-নিয়ন্ত্রিত হতে পারে — `javascript:` / `data:` স্কিম দিয়ে
  // src ও window.open() দুটোতেই কোড এক্সিকিউশন সম্ভব ছিল। শুধু সেই URL-ই গ্রহণ করা
  // হচ্ছে যেটা একই origin-এর relative path অথবা স্পষ্টভাবে http(s)। অন্য কিছু হলে null
  // (fail-closed — মিডিয়াটা রেন্ডারই হবে না)।
  function safeMediaUrl(url) {
    if (!url) return null;
    const raw = String(url).trim();
    if (/^\/[^/\\]/.test(raw)) return raw; // "/uploads/..." — protocol-relative "//" নয়
    try {
      const parsed = new URL(raw, window.location.origin);
      return (parsed.protocol === 'http:' || parsed.protocol === 'https:') ? parsed.href : null;
    } catch (e) {
      return null;
    }
  }

  socket.emit('join_admin');

  // ওপরের চারটা কার্ড — সার্ভার থেকে রিয়েল-টাইম সংখ্যা (কোনো ডেমো/হার্ডকোড মান নেই)
  async function loadStats() {
      try {
          const res = await fetch('/chat/admin/stats');
          if (!res.ok) return;
          const s = await res.json();
          const map = { 'stat-total': s.total, 'stat-active': s.active, 'stat-pending': s.pending, 'stat-resolved': s.resolved };
          Object.keys(map).forEach(function (id) {
              const el = document.getElementById(id);
              if (el) el.textContent = String(Number(map[id]) || 0);
          });
      } catch (e) { console.error(e); }
  }

  function isMobileView() { return window.innerWidth < 1024; }

  // তালিকা ↔ কথোপকথন। মোবাইলে একবারে একটাই দেখা যায়; ডেস্কটপে পাশাপাশি।
  function showConversationList() {
      document.documentElement.classList.remove('wa-chat-open');
      currentUserId = null;
      currentSupportStatus = null;
      const panel = document.getElementById('conversations-panel');
      if (panel) panel.classList.remove('chat-mobile-hidden');
      document.getElementById('chat-area').style.display = 'none';
      document.getElementById('no-chat').style.display = '';
      document.querySelectorAll('#conversations-list > div').forEach(d => d.classList.remove('is-active'));
      loadConversations();
  }

  // কিবোর্ড খুললে দৃশ্যমান উচ্চতা কমে — সেই মাপে চ্যাট বসে, লেখার ঘর কিবোর্ডের ওপরে থাকে
  function fitViewport() {
      const vv = window.visualViewport;
      document.documentElement.style.setProperty('--wa-vh', (vv ? vv.height : window.innerHeight) + 'px');
      document.documentElement.style.setProperty('--wa-top', (vv ? vv.offsetTop : 0) + 'px');
  }
  if (window.visualViewport) {
      window.visualViewport.addEventListener('resize', fitViewport);
      window.visualViewport.addEventListener('scroll', fitViewport);
  }
  window.addEventListener('resize', fitViewport);

  // Load conversations
  async function loadConversations() {
      loadStats();
      try {
          const res = await fetch('/chat/admin/conversations');
          const users = await res.json();

          const container = document.getElementById('conversations-list');
          container.innerHTML = '';

          if (!Array.isArray(users) || users.length === 0) {
              container.innerHTML = `<div class="p-4 text-center u-text-2 text-sm">${T('ajs_chat_no_conversations')}</div>`;
              return;
          }

          users.forEach(user => {
              // হোয়াটসঅ্যাপের মতো সারি: নাম + শেষ মেসেজ + সময়; না-দেখা মেসেজ থাকলে নাম মোটা ও সবুজ সংখ্যা
              const div = document.createElement('div');
              const unread = Number(user.unread_count) || 0;
              const isUnread = unread > 0;
              div.className = `wa-row${isUnread ? ' is-unread' : ''}${currentUserId === user.id ? ' is-active' : ''}`;

              const lastPreview = user.last_message
                  ? user.last_message
                  : (user.last_file_url ? T('ajs_chat_file_sent') : T('ajs_chat_no_messages'));
              const prefix = user.last_is_admin ? '<i class="fas fa-check-double wa-tick"></i> ' : '';
              const status = user.support_status || 'ai';
              const badgeClass = STATUS_BADGE_CLASS[status] || STATUS_BADGE_CLASS.ai;
              const initial = escapeHtml(String(user.username || '?').trim().charAt(0).toUpperCase() || '?');

              div.innerHTML = `
                  <div class="wa-avatar wa-avatar--${(Number(user.id) || 0) % 6}">${initial}</div>
                  <div class="wa-row-body">
                      <div class="wa-row-top">
                          <span class="wa-name">${escapeHtml(user.username)}</span>
                          <span class="wa-time">${escapeHtml(listTime(user.last_message_time))}</span>
                      </div>
                      <div class="wa-row-bottom">
                          <span class="wa-preview">${prefix}${escapeHtml(lastPreview)}</span>
                          ${status === 'waiting' ? `<span class="wa-status ${badgeClass}">${escapeHtml(statusLabel(status))}</span>` : ''}
                          ${isUnread ? `<span class="wa-unread">${unread > 99 ? '99+' : unread}</span>` : ''}
                      </div>
                  </div>
              `;

              div.onclick = () => selectUser(user.id, user.username, div, status);
              container.appendChild(div);
          });
      } catch (e) {
          console.error(e);
      }
  }

  // Search conversations
  function attachSearch() {
    var searchEl = document.getElementById('search-conversation');
    if (!searchEl) return;
    searchEl.addEventListener('input', function() {
        const term = this.value.toLowerCase();
        document.querySelectorAll('#conversations-list > div').forEach(div => {
            const text = div.textContent.toLowerCase();
            div.style.display = text.includes(term) ? '' : 'none';
        });
    });
  }

  function updateActionButtons() {
      const acceptBtn = document.getElementById('btn-accept-live');
      const resolveBtn = document.getElementById('btn-resolve-live');
      if (!acceptBtn || !resolveBtn) return;
      const status = currentSupportStatus || 'ai';
      acceptBtn.classList.toggle('hidden', !(status === 'ai' || status === 'waiting'));
      resolveBtn.classList.toggle('hidden', !(status === 'waiting' || status === 'connected'));
  }

  function selectUser(userId, username, el, status) {
      currentUserId = userId;
      currentSupportStatus = status || 'ai';
      seenByCurrentUser = false;

      // Highlight selected
      document.querySelectorAll('#conversations-list > div').forEach(d => d.classList.remove('is-active'));
      if (el) el.classList.add('is-active');

      // Show chat area — ফোনে পুরো স্ক্রিন (WhatsApp-এর মতো), উপরে ব্যাক বোতাম
      document.getElementById('chat-area').style.display = 'flex';
      document.documentElement.classList.add('wa-chat-open');
      fitViewport();
      document.getElementById('no-chat').style.display = 'none';
      // user-info-panel-এর 'hidden lg:block' ক্লাস অপরিবর্তিত থাকে: ডেস্কটপে সাইডে দেখায়,
      // মোবাইলে লুকানো থাকে (আগে এটা মোবাইলেও খুলে গিয়ে কথোপকথনকে চেপে ধরত)।
      const panel = document.getElementById('conversations-panel');
      if (panel) panel.classList.add('chat-mobile-hidden');
      if (isMobileView()) {
          window.scrollTo({ top: 0 });
      }

      document.getElementById('chat-header').textContent = username;
      updateActionButtons();

      // Load user info (you can enhance this with real API)
      document.getElementById('info-username').textContent = username;
      document.getElementById('info-userid').textContent = `User ID: ${userId}`;
      document.getElementById('info-joined').textContent = 'Recently';
      document.getElementById('info-bets').textContent = '—';
      document.getElementById('info-balance').textContent = '—';

      loadChatHistory(userId);
  }

  // ইউজারের লাইভ এজেন্ট অনুরোধ admin এই বাটনে accept করে —
  // ব্যাকএন্ডে (routes/chat.js) atomic UPDATE ... WHERE support_status IN ('ai','waiting')
  // থাকায় দুইজন admin একসাথে একই conversation accept করতে পারবে না।
  async function acceptLiveAgent() {
      if (!currentUserId) return;
      try {
          const res = await fetch(`/chat/admin/accept/${currentUserId}`, { method: 'POST' });
          const data = await res.json();
          if (data && data.status) {
              currentSupportStatus = data.status;
              updateActionButtons();
              loadConversations();
          }
      } catch (e) { console.error(e); }
  }

  async function resolveLiveAgent() {
      if (!currentUserId) return;
      try {
          const res = await fetch(`/chat/admin/resolve/${currentUserId}`, { method: 'POST' });
          const data = await res.json();
          if (data && data.status) {
              currentSupportStatus = data.status;
              updateActionButtons();
              loadConversations();
          }
      } catch (e) { console.error(e); }
  }

  async function loadChatHistory(userId) {
      const messagesDiv = document.getElementById('messages');
      messagesDiv.innerHTML = '';

      try {
          const res = await fetch(`/chat/admin/history/${userId}`);
          const messages = await res.json();

          if (Array.isArray(messages)) {
              messages.forEach(msg => {
                  appendMessage(msg.message, msg.is_admin, msg.created_at, msg.file_url, msg.file_type, msg.is_read);
              });
              // সর্বশেষ নিজের (অ্যাডমিনের) মেসেজটা ইউজার আগেই দেখেছে কিনা, তা ইতিহাস থেকে বোঝা
              const lastOwn = [...messages].reverse().find(m => m.is_admin);
              seenByCurrentUser = !!(lastOwn && lastOwn.is_read);
              renderSeenIndicator();
              scrollToBottom();
          }
      } catch (e) {
          console.error(e);
      }

      // এই কনভারসেশন খোলার ফলে সার্ভারে unread মেসেজ read হয়ে গেছে — সাইডবারের ব্যাজ রিফ্রেশ করা
      loadConversations();
  }

  function appendMessage(text, isAdmin, timestamp, fileUrl, fileType, isRead) {
      const messagesDiv = document.getElementById('messages');
      const prev = messagesDiv.lastElementChild;
      const grouped = prev && prev.dataset.admin === String(isAdmin);

      const div = document.createElement('div');
      div.className = `wa-msg ${isAdmin ? 'wa-msg--out' : 'wa-msg--in'}${grouped ? ' is-grouped' : ''}`;
      div.dataset.admin = String(isAdmin);

      // মেসেজের বডি ও মিডিয়া — দুটোই ইউজার-নিয়ন্ত্রিত: টেক্সট textContent-এ, src প্রপার্টি হিসেবে যাচাই করা URL
      const wrap = document.createElement('div');
      wrap.className = 'wa-bubble';

      const mediaUrl = safeMediaUrl(fileUrl);
      if (mediaUrl) {
          if (fileType === 'image') {
              const img = document.createElement('img');
              img.src = mediaUrl;
              img.alt = '';
              img.className = 'wa-media';
              img.addEventListener('click', () => window.open(mediaUrl, '_blank', 'noopener'));
              wrap.appendChild(img);
          } else if (fileType === 'video') {
              const video = document.createElement('video');
              video.src = mediaUrl;
              video.controls = true;
              video.className = 'wa-media';
              wrap.appendChild(video);
          }
      }

      if (text) {
          const bubble = document.createElement('div');
          bubble.className = 'wa-text';
          bubble.textContent = text;
          wrap.appendChild(bubble);
      }

      const timeEl = document.createElement('div');
      timeEl.className = 'wa-meta';
      timeEl.textContent = new Date(timestamp).toLocaleTimeString('bn-BD', { hour: '2-digit', minute: '2-digit' });
      if (isAdmin) {
          const tick = document.createElement('i');
          // ✓ পাঠানো, নীল ✓✓ ইউজার দেখেছে
          tick.className = isRead ? 'fas fa-check-double wa-tick is-seen' : 'fas fa-check wa-tick';
          timeEl.appendChild(document.createTextNode(' '));
          timeEl.appendChild(tick);
      }
      wrap.appendChild(timeEl);

      div.appendChild(wrap);
      messagesDiv.appendChild(div);
      if (isAdmin) { seenByCurrentUser = false; renderSeenIndicator(); }
  }

  // Messenger-এর মতো "Seen" রিসিট — নিজের (অ্যাডমিনের) সর্বশেষ মেসেজের নিচে দেখানো হয়
  function renderSeenIndicator() {
      const messagesDiv = document.getElementById('messages');
      const old = messagesDiv.querySelector('.seen-indicator');
      if (old) old.remove();
      if (!seenByCurrentUser) return;
      messagesDiv.querySelectorAll('.wa-msg--out .wa-tick').forEach(function (i) { i.className = 'fas fa-check-double wa-tick is-seen'; });

      // সর্বশেষ নিজের (অ্যাডমিনের) মেসেজ বাবলটা খুঁজে বের করা
      const rows = [...messagesDiv.children];
      const lastOwn = [...rows].reverse().find(r => r.dataset.admin === 'true');
      if (!lastOwn) return;

      const seenEl = document.createElement('div');
      seenEl.className = 'seen-indicator flex justify-end';
      seenEl.innerHTML = `<div class="text-[10px] u-text-2 mt-0.5 px-1 flex items-center gap-1"><i class="fas fa-check-double u-brand"></i> ${T('ajs_chat_seen')}</div>`;
      lastOwn.after(seenEl);
  }

  function scrollToBottom() {
      const messagesDiv = document.getElementById('messages');
      messagesDiv.scrollTop = messagesDiv.scrollHeight;
  }

  // File handling
  const fileInput = document.getElementById('file-input');
  const filePreview = document.getElementById('file-preview');
  const previewName = document.getElementById('preview-name');

  fileInput.addEventListener('change', () => {
      const file = fileInput.files[0];
      if (!file) return;
      selectedFile = file;
      selectedFileType = file.type.startsWith('video') ? 'video' : 'image';
      filePreview.classList.remove('hidden');
      previewName.textContent = file.name;
  });

  function clearFile() {
      selectedFile = null;
      selectedFileType = null;
      fileInput.value = '';
      filePreview.classList.add('hidden');
  }

  // Send message
  async function sendMessage() {
      const text = document.getElementById('message-input').value.trim();
      if (!text && !selectedFile) return;
      if (!currentUserId) return;

      let fileUrl = null;
      let fileType = null;

      if (selectedFile) {
          const formData = new FormData();
          formData.append('file', selectedFile);
          try {
              const res = await fetch('/chat/upload', { method: 'POST', body: formData });
              const data = await res.json();
              fileUrl = data.url;
              fileType = selectedFileType;
          } catch (e) {
              if (window.AdminUI) window.AdminUI.toast(T('ajs_upload_failed'), 'error');
              return;
          }
      }

      socket.emit('send_message', {
          senderId: adminId,
          receiverId: currentUserId,
          message: text,
          isAdmin: true,
          fileUrl,
          fileType
      });

      appendMessage(text, true, new Date(), fileUrl, fileType);
      document.getElementById('message-input').value = '';
      clearFile();
      scrollToBottom();
  }

  document.getElementById('send-button').addEventListener('click', sendMessage);
  document.getElementById('message-input').addEventListener('keypress', (e) => {
      if (e.key === 'Enter') sendMessage();
  });

  // Quick actions
  function viewUserProfile() {
      if (currentUserId) {
          window.location.href = `/admin/users/${currentUserId}`;
      }
  }

  // ব্লক করা হয় ইউজারের পাতায় (সেখানে নাম-সহ নিশ্চিতকরণ ও অডিট আছে) — আগে এখানে
  // কিছু না করেই "User banned" দেখাত।
  function quickBanUser() {
      if (!currentUserId) return;
      window.location.href = `/admin/users/${currentUserId}#security`;
  }

  function refreshConversations() {
      loadConversations();
  }

  // চ্যাট এক্সপোর্টের সার্ভার-রুট নেই — আগে মিথ্যা "exported" দেখাত; এখন সৎভাবে জানায়।
  function exportChatLogs() {
      if (window.AdminUI) window.AdminUI.toast(T('ajs_chat_export_unavailable'), 'warning');
  }

  // Socket listeners
  socket.on('new_message', (data) => {
      if (data.senderId === currentUserId || data.receiverId === currentUserId) {
          appendMessage(data.message, data.isAdmin, data.createdAt || data.created_at, data.fileUrl, data.fileType);
          scrollToBottom();
      }
      // Refresh list to show latest message
      loadConversations();
  });

  // অন্য admin conversation accept/resolve করলে, বা ইউজার নতুন করে লাইভ
  // এজেন্ট চাইলে — এই admin-এর লিস্ট/বাটন রিয়েল-টাইমে সিঙ্ক থাকা
  socket.on('support_status', (data) => {
      loadConversations();
      if (data && currentUserId && data.userId === currentUserId) {
          currentSupportStatus = data.status;
          updateActionButtons();
      }
  });

  // পেজ প্রস্তুত হলে boot() এটাকে ডাকে — আগে এই তিনটে স্টেটমেন্ট
  // স্ক্রিপ্টের top level-এ ছিল, ইনলাইন ব্লক হিসেবে DOM-এর পরে চলত বলে।
  function start() {
    loadConversations();
    attachSearch();
    setTimeout(function () { loadConversations(); }, 800);
    setInterval(loadStats, 30000);
  }

  function initHooks() {
    document.querySelectorAll('[data-chat-action]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var action = btn.getAttribute('data-chat-action');
        if (action === 'refresh') refreshConversations();
        else if (action === 'export') exportChatLogs();
        else if (action === 'back') showConversationList();
        else if (action === 'view-profile') viewUserProfile();
        else if (action === 'quick-ban') quickBanUser();
        else if (action === 'clear-file') clearFile();
        else if (action === 'accept-live') acceptLiveAgent();
        else if (action === 'resolve-live') resolveLiveAgent();
      });
    });
  }

  function boot() {
    var config = readJsonBlock('adminChatConfig') || {};
    adminId = config.adminId;
    statusLabels = config.statusLabels || {};
    initHooks();
    start();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
