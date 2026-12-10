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
      currentUserId = null;
      currentSupportStatus = null;
      const panel = document.getElementById('conversations-panel');
      if (panel) panel.classList.remove('chat-mobile-hidden');
      document.getElementById('chat-area').style.display = 'none';
      document.getElementById('no-chat').style.display = '';
      document.querySelectorAll('#conversations-list > div').forEach(d => d.classList.remove('u-bg-elevated'));
      loadConversations();
  }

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
              const div = document.createElement('div');
              const isUnread = Number(user.unread_count) > 0;
              // আনরিড কথোপকথন উজ্জ্বল অ্যাম্বার ব্যাকগ্রাউন্ড + বাম বর্ডারে হাইলাইট — সাপোর্ট মেসেজ মিস না হয়
              const rowHighlight = isUnread
                  ? 'u-bg-warning-soft border-l-4 u-border-warning ring-1'
                  : (currentUserId === user.id ? 'u-bg-elevated' : '');
              div.className = `p-3.5 mx-1 u-r-card cursor-pointer flex items-center gap-3 u-hover-bg ${rowHighlight}`;

              const lastPreview = user.last_message
                  ? user.last_message
                  : (user.last_file_url ? T('ajs_chat_file_sent') : T('ajs_chat_no_messages'));
              const prefix = user.last_is_admin ? T('ajs_chat_you') + ': ' : '';
              const status = user.support_status || 'ai';
              const badgeClass = STATUS_BADGE_CLASS[status] || STATUS_BADGE_CLASS.ai;

              div.innerHTML = `
                  <div class="w-9 h-9 u-bg-elevated rounded-full flex-shrink-0 flex items-center justify-center relative">
                      <i class="fas fa-user u-text-2"></i>
                      ${isUnread ? '<span class="absolute -top-0.5 -right-0.5 w-3 h-3 u-bg-warning-soft rounded-full border-2 u-border-strong u-warning"></span>' : ''}
                  </div>
                  <div class="flex-1 min-w-0">
                      <div class="flex items-center justify-between gap-2">
                          <div class="font-medium truncate ${isUnread ? 'u-text-1 font-bold' : 'u-text-1'}">${escapeHtml(user.username)}</div>
                          <span class="flex-shrink-0 text-[9px] font-bold px-1.5 py-0.5 rounded-full ${badgeClass}">${escapeHtml(statusLabel(status))}</span>
                      </div>
                      <div class="flex items-center justify-between gap-2">
                          <div class="text-xs truncate ${isUnread ? 'u-warning font-semibold' : 'u-text-2'}">${prefix}${escapeHtml(lastPreview)}</div>
                          ${isUnread ? `<span class="flex-shrink-0 min-w-[18px] h-[18px] px-1 u-bg-warning-soft u-text-3 text-[10px] font-bold rounded-full flex items-center justify-center u-warning">${Number(user.unread_count) > 9 ? '9+' : Number(user.unread_count) || 0}</span>` : ''}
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
      document.querySelectorAll('#conversations-list > div').forEach(d => d.classList.remove('u-bg-elevated'));
      if (el) el.classList.add('u-bg-elevated');

      // Show chat area
      document.getElementById('chat-area').style.display = 'flex';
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
                  appendMessage(msg.message, msg.is_admin, msg.created_at, msg.file_url, msg.file_type);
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

  function appendMessage(text, isAdmin, timestamp, fileUrl, fileType) {
      const messagesDiv = document.getElementById('messages');
      const prev = messagesDiv.lastElementChild;
      const grouped = prev && prev.dataset.admin === String(isAdmin);

      const div = document.createElement('div');
      div.className = `flex ${isAdmin ? 'justify-end' : 'justify-start'}`;
      div.dataset.admin = String(isAdmin);
      div.style.marginTop = grouped ? '2px' : '12px';

      // মেসেজের বডি ও মিডিয়া — দুটোই ইউজার-নিয়ন্ত্রিত, তাই innerHTML স্ট্রিং-কনক্যাটের
      // বদলে DOM API দিয়ে বানানো হচ্ছে: টেক্সট যায় textContent-এ (কখনোই HTML হিসেবে
      // পার্স হয় না), আর src সেট হয় প্রপার্টি হিসেবে যাচাই করা URL দিয়ে।
      const wrap = document.createElement('div');
      wrap.className = 'max-w-[75%]';

      const mediaUrl = safeMediaUrl(fileUrl);
      if (mediaUrl) {
          if (fileType === 'image') {
              const img = document.createElement('img');
              img.src = mediaUrl;
              img.className = 'max-w-[220px] u-r-card mb-1 cursor-pointer';
              // inline onclick হ্যান্ডলারে URL বসালে সেটা আবার JS কনটেক্সটে ইনজেকশনের পথ
              // খুলে দিত — তাই addEventListener + noopener দিয়ে খোলা হচ্ছে।
              img.addEventListener('click', () => window.open(mediaUrl, '_blank', 'noopener'));
              wrap.appendChild(img);
          } else if (fileType === 'video') {
              const video = document.createElement('video');
              video.src = mediaUrl;
              video.controls = true;
              video.className = 'max-w-[220px] u-r-card mb-1';
              wrap.appendChild(video);
          }
      }

      if (text) {
          const bubble = document.createElement('div');
          bubble.className = `px-4 py-2.5 rounded-3xl text-sm ${isAdmin ? 'u-bg-warning-soft u-text-3 u-warning' : 'u-bg-elevated u-text-1 font-medium ring-1'}`;
          bubble.textContent = text;
          // ফর্মের রিপোর্ট বহু লাইনের — লাইন ভাঙা বজায় রাখা
          bubble.style.whiteSpace = 'pre-wrap';
          wrap.appendChild(bubble);
      }

      const timeEl = document.createElement('div');
      timeEl.className = `text-[10px] u-text-3 mt-1 px-1 ${isAdmin ? 'text-right' : ''}`;
      timeEl.textContent = new Date(timestamp).toLocaleTimeString('bn-BD', { hour: '2-digit', minute: '2-digit' });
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
