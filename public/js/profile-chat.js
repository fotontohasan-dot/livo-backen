// views/profile/chat.ejs-এর আচরণ: ক্যাটাগরি মেনু, তথ্য-ফর্ম ও লাইভ এজেন্ট চ্যাট।
// কোনো ইনলাইন হ্যান্ডলার নেই (CSP script-src-attr 'none')।
//
// সার্ভার-সাইড মান (user id, ক্যাটাগরি, অনুবাদ) একটা
// <script type="application/json"> ব্লক থেকে আসে — ওটা executable নয়,
// তাই CSP-তে কোনো ছাড় লাগে না।
//
// docs/CSP.md, ধাপ ২।

(function () {
  'use strict';

  var config = {};
  var socket = null;
  var userId = null;

  var messagesDiv, messageInput, sendButton, fileInput, filePreview, previewImg, previewName;
  var selectedFile = null;
  var selectedFileType = null;

  // ==== মেনু → (ফর্ম) → লাইভ এজেন্ট চ্যাট ====
  // তিনটি ভিউর একটিই একসময় দেখা যায়: ক্যাটাগরি মেনু, তথ্য-ফর্ম, লাইভ চ্যাট।
  var menuPanel, reportPanel, chatPanel, statusBanner, openChatBtn, newReplyNotice;
  var reportForm, reportTitle, reportError, reportSubmit;
  var currentView = null;
  var activeCategory = null;
  var historyReady = null;

  function isActiveStatus(status) {
    return status === 'waiting' || status === 'connected';
  }

  function showView(name) {
    currentView = name;
    menuPanel.hidden = name !== 'menu';
    reportPanel.hidden = name !== 'form';
    chatPanel.hidden = name !== 'chat';
    // চ্যাট পুরো স্ক্রিনে — নিচের পাতা স্ক্রল হয় না; ব্যাক চাপলে মেনুতে ফেরে
    document.documentElement.classList.toggle('sc-chat-open', name === 'chat');
    if (name === 'chat') {
      fitViewport();
      newReplyNotice.hidden = true;
      scrollToBottom();
    }
  }

  function applyStatus(status) {
    if (!statusBanner) return;
    if (status === 'waiting') statusBanner.textContent = t('chat_status_waiting');
    else if (status === 'connected') statusBanner.textContent = t('chat_status_connected');
    else if (status === 'resolved') statusBanner.textContent = t('chat_status_resolved');
    else statusBanner.textContent = '';
  }

  // এজেন্টের উত্তর এলে ইউজার যেন দেখতে পান। ফর্ম পূরণের মাঝখানে হঠাৎ ভিউ বদলানো
  // হয় না (লেখা হারানোর অনুভূতি হয়) — বদলে ওপরে একটা নোটিশ দেখানো হয়।
  function surfaceAgentActivity() {
    if (openChatBtn) openChatBtn.hidden = false;
    if (currentView === 'form') newReplyNotice.hidden = false;
    else if (currentView !== 'chat') showView('chat');
  }

  function postJson(url, body) {
    return fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', 'Accept': 'application/json' },
      body: JSON.stringify(body)
    }).then(function (res) {
      return res.json().catch(function () { return {}; }).then(function (data) {
        return { ok: res.ok, data: data || {} };
      });
    });
  }

  // multipart (ফাইলসহ) POST — Content-Type ব্রাউজার নিজেই boundary-সহ বসায়
  function postForm(url, formData) {
    return fetch(url, { method: 'POST', headers: { 'Accept': 'application/json' }, body: formData })
      .then(function (res) {
        return res.json().catch(function () { return {}; }).then(function (data) {
          return { ok: res.ok, data: data || {} };
        });
      });
  }

  var MAX_PROOF_FILES = 4;
  var MAX_PROOF_BYTES = 30 * 1024 * 1024;
  // বাছাই করা প্রমাণ-ফাইল নিজের অ্যারেতে থাকে (FileList থেকে একটা মোছা যায় না)
  var proofs = { image: [], video: [] };

  function proofCount() { return proofs.image.length + proofs.video.length; }

  function renderProofList() {
    var list = document.getElementById('report-proof-list');
    if (!list) return;
    list.textContent = '';
    ['image', 'video'].forEach(function (kind) {
      proofs[kind].forEach(function (file, index) {
        var li = document.createElement('li');
        var name = document.createElement('span');
        name.className = 'sc-file-name';
        name.textContent = (kind === 'video' ? '🎥 ' : '🖼 ') + file.name;
        var remove = document.createElement('button');
        remove.type = 'button';
        remove.className = 'sc-file-remove';
        remove.textContent = '✕';
        remove.setAttribute('aria-label', 'remove');
        remove.addEventListener('click', function () {
          proofs[kind].splice(index, 1);
          renderProofList();
        });
        li.appendChild(name);
        li.appendChild(remove);
        list.appendChild(li);
      });
    });
    var shotBox = document.querySelector('label[for="report-shots"]');
    var videoBox = document.querySelector('label[for="report-video"]');
    if (shotBox) { shotBox.classList.toggle('sc-done', proofs.image.length > 0); shotBox.classList.remove('sc-input-invalid'); }
    if (videoBox) { videoBox.classList.toggle('sc-done', proofs.video.length > 0); videoBox.classList.remove('sc-input-invalid'); }
  }

  function addProofs(kind, input) {
    var files = Array.prototype.slice.call(input.files || []);
    input.value = '';
    var error = null;
    files.forEach(function (file) {
      if (error) return;
      if (file.size > MAX_PROOF_BYTES) { error = t('chat_report_proof_too_big'); return; }
      if (kind === 'video') proofs.video = [file];            // ভিডিও একটাই — নতুনটা আগেরটা বদলায়
      else if (proofCount() - proofs.video.length >= MAX_PROOF_FILES - 1) error = t('chat_report_proof_too_many');
      else proofs.image.push(file);
    });
    renderProofList();
    if (error) showFormError(error, null);
    else clearFormError();
  }

  function resetProofs() { proofs = { image: [], video: [] }; renderProofList(); }

  function showSubmitted(data) {
    if (data.message) {
      appendMessage(data.message.message, false, data.message.createdAt);
    }
    applyStatus(data.status);
    openChatBtn.hidden = false;
    showView('chat');
  }

  // ---- মেনু ----
  function setMenuBusy(busy) {
    document.querySelectorAll('[data-category]').forEach(function (btn) { btn.disabled = busy; });
  }

  function chooseCategory(key) {
    var category = config.categories && config.categories[key];
    if (!category) return;
    if (category.form) {
      openForm(key);
      return;
    }
    setMenuBusy(true);
    historyReady
      .then(function () { return postJson('/chat/live-agent', { category: key }); })
      .then(function (r) {
        if (!r.ok) { chatNotify(r.data.error || t('chat_report_failed')); return; }
        showSubmitted(r.data);
      })
      .catch(function () { chatNotify(t('chat_report_failed')); })
      .then(function () { setMenuBusy(false); });
  }

  // ---- ফর্ম ----
  function clearFormError() {
    reportError.hidden = true;
    reportForm.querySelectorAll('input, .sc-upload').forEach(function (input) {
      input.classList.remove('sc-input-invalid');
    });
  }

  function showFormError(text, field) {
    reportError.textContent = text;
    reportError.hidden = false;
    var input = field && reportForm.elements.namedItem(field);
    if (input) {
      input.classList.add('sc-input-invalid');
      input.focus();
    }
  }

  function openForm(key) {
    var category = config.categories[key];
    if (activeCategory !== key) { reportForm.reset(); resetProofs(); }
    activeCategory = key;
    clearFormError();
    reportTitle.textContent = category.title;
    reportForm.querySelectorAll('[data-optional]').forEach(function (mark) {
      mark.hidden = category.required.indexOf(mark.getAttribute('data-optional')) !== -1;
    });
    showView('form');
  }

  function submitReport(event) {
    event.preventDefault();
    clearFormError();
    var category = config.categories[activeCategory];
    if (!category) return;

    var body = { category: activeCategory };
    var missing = null;
    ['senderNumber', 'receiverNumber', 'transactionId', 'occurredAt'].forEach(function (field) {
      var input = reportForm.elements.namedItem(field);
      body[field] = input.value.trim();
      if (!missing && !body[field] && category.required.indexOf(field) !== -1) missing = field;
    });
    if (missing) {
      showFormError(t('chat_report_required'), missing);
      return;
    }

    // প্রমাণ: কমপক্ষে ১টি স্ক্রিনশট ও ১টি ভিডিও বাধ্যতামূলক
    var formData = new FormData();
    Object.keys(body).forEach(function (k) { formData.append(k, body[k]); });
    if (category.proofRequired) {
      var markInvalid = function (sel) { var el = document.querySelector(sel); if (el) el.classList.add('sc-input-invalid'); };
      if (!proofs.image.length) { showFormError(t('chat_report_proof_screenshot_missing')); markInvalid('label[for="report-shots"]'); return; }
      if (!proofs.video.length) { showFormError(t('chat_report_proof_video_missing')); markInvalid('label[for="report-video"]'); return; }
      proofs.image.concat(proofs.video).forEach(function (f) { formData.append('proofs', f); });
    }

    reportSubmit.disabled = true;
    historyReady
      .then(function () { return postForm('/chat/report', formData); })
      .then(function (r) {
        if (!r.ok) {
          showFormError(r.data.error || t('chat_report_failed'), r.data.field);
          return;
        }
        reportForm.reset();
        resetProofs();
        activeCategory = null;
        showSubmitted(r.data);
        if (r.data.duplicate) statusBanner.textContent = t('chat_report_duplicate');
      })
      .catch(function () { showFormError(t('chat_report_failed')); })
      .then(function () { reportSubmit.disabled = false; });
  }

  function readConfig() {
    var el = document.getElementById('chatConfig');
    if (!el) return {};
    try {
      return JSON.parse(el.textContent) || {};
    } catch (e) {
      return {};
    }
  }
  // নেটিভ alert-এর বদলে টোস্ট (ui-hooks.js → Bet420UI)
  function chatNotify(msg) { if (window.Bet420UI) window.Bet420UI.notify(msg, 'error', 6000); }


  function t(key, fallback) {
    var value = config.t && config.t[key];
    return value == null || value === '' ? (fallback || '') : value;
  }

  function clearFile() {
    selectedFile = null;
    selectedFileType = null;
    fileInput.value = '';
    filePreview.style.display = 'none';
    previewImg.style.display = 'none';
    previewName.textContent = '';
  }

  function appendMessage(text, isAdmin, timestamp, fileUrl, fileType) {
    // এজেন্ট বাঁয়ে, ইউজার ডানে (WhatsApp-এর মতো); লেখা textContent-এ — কখনো HTML নয়
    var div = document.createElement('div');
    div.className = 'sc-msg ' + (isAdmin ? 'sc-in' : 'sc-out');

    var inner = document.createElement('div');
    inner.className = 'sc-bubble';

    if (fileUrl) {
      if (fileType === 'image') {
        var img = document.createElement('img');
        img.src = fileUrl;
        img.alt = '';
        img.className = 'sc-bubble-media';
        img.addEventListener('click', function () { window.open(fileUrl, '_blank', 'noopener'); });
        inner.appendChild(img);
      } else if (fileType === 'video') {
        var video = document.createElement('video');
        video.src = fileUrl;
        video.controls = true;
        video.className = 'sc-bubble-media';
        inner.appendChild(video);
      }
    }

    if (text) {
      var p = document.createElement('p');
      p.className = 'sc-bubble-text';
      p.textContent = text;
      inner.appendChild(p);
    }

    var time = document.createElement('span');
    time.className = 'sc-bubble-time';
    time.textContent = new Date(timestamp).toLocaleTimeString('bn-BD', { hour: '2-digit', minute: '2-digit' });
    inner.appendChild(time);

    div.appendChild(inner);
    messagesDiv.appendChild(div);
  }

  // কিবোর্ড খুললে দৃশ্যমান উচ্চতা কমে — সেই মাপে চ্যাট বসানো হয়, যাতে লেখার ঘর কিবোর্ডের
  // ঠিক ওপরে থাকে আর পাতা ওপর-নিচ লাফায় না
  function fitViewport() {
    var vv = window.visualViewport;
    var h = vv ? vv.height : window.innerHeight;
    document.documentElement.style.setProperty('--sc-vh', h + 'px');
    if (chatPanel && !chatPanel.hidden) {
      chatPanel.style.top = (vv ? vv.offsetTop : 0) + 'px';
      scrollToBottom();
    }
  }

  function scrollToBottom() {
    messagesDiv.scrollTop = messagesDiv.scrollHeight;
  }

  async function sendMessage() {
    var text = messageInput.value.trim();
    if (!text && !selectedFile) return;

    // ==== রিয়েল-টাইম ফ্রন্টএন্ড ফিল্টার — পাঠানোর আগে শেষবার চেক ====
    if (text && window.contentFilterIsBad && window.contentFilterIsBad(text)) {
      chatNotify(t('filter_warning', '⚠️ আপনার লেখায় অনুপযুক্ত/অশ্লীল কনটেন্ট আছে। অনুগ্রহ করে ঠিক করে আবার পাঠান।'));
      return;
    }

    var fileUrl = null;
    var fileType = null;

    if (selectedFile) {
      var formData = new FormData();
      formData.append('file', selectedFile);
      try {
        var res = await fetch('/chat/upload', { method: 'POST', body: formData });
        var data = await res.json().catch(function () { return {}; });
        if (!res.ok || !data.url) { chatNotify((data && data.error) || t('upload_fail')); return; } // লেখা ঘরে থেকে যায়
        fileUrl = data.url;
        fileType = selectedFileType;
      } catch (e) {
        chatNotify(t('upload_fail'));
        return;
      }
    }

    socket.emit('send_message', {
      senderId: userId,
      receiverId: null,
      message: text,
      isAdmin: false,
      fileUrl: fileUrl,
      fileType: fileType
    });

    appendMessage(text, false, new Date(), fileUrl, fileType);
    openChatBtn.hidden = false;
    messageInput.value = '';
    clearFile();
    scrollToBottom();
  }

  function init() {
    config = readConfig();
    userId = config.userId;

    messagesDiv = document.getElementById('messages');
    messageInput = document.getElementById('message-input');
    sendButton = document.getElementById('send-button');
    fileInput = document.getElementById('file-input');
    filePreview = document.getElementById('file-preview');
    previewImg = document.getElementById('preview-img');
    previewName = document.getElementById('preview-name');
    if (!messagesDiv || !messageInput || !sendButton) return;

    menuPanel = document.getElementById('support-menu');
    reportPanel = document.getElementById('report-panel');
    chatPanel = document.getElementById('live-chat-panel');
    statusBanner = document.getElementById('support-status-banner');
    openChatBtn = document.getElementById('open-chat');
    newReplyNotice = document.getElementById('new-reply-notice');
    reportForm = document.getElementById('report-form');
    reportTitle = document.getElementById('report-title');
    reportError = document.getElementById('report-error');
    reportSubmit = document.getElementById('report-submit');
    if (!menuPanel || !reportPanel || !chatPanel || !reportForm) return;

    document.querySelectorAll('[data-category]').forEach(function (btn) {
      btn.addEventListener('click', function () { chooseCategory(btn.getAttribute('data-category')); });
    });
    document.querySelectorAll('[data-show-menu]').forEach(function (btn) {
      btn.addEventListener('click', function () { showView('menu'); });
    });
    openChatBtn.addEventListener('click', function () { showView('chat'); });
    newReplyNotice.addEventListener('click', function () { showView('chat'); });
    reportForm.addEventListener('submit', submitReport);
    var shotsInput = document.getElementById('report-shots');
    var videoInput = document.getElementById('report-video');
    if (shotsInput) shotsInput.addEventListener('change', function () { addProofs('image', shotsInput); });
    if (videoInput) videoInput.addEventListener('change', function () { addProofs('video', videoInput); });

    if (window.visualViewport) {
      window.visualViewport.addEventListener('resize', fitViewport);
      window.visualViewport.addEventListener('scroll', fitViewport);
    }
    window.addEventListener('resize', fitViewport);
    fitViewport();

    socket = window.livoSocket();
    socket.emit('join', userId);

    document.querySelectorAll('[data-clear-file]').forEach(function (btn) {
      btn.addEventListener('click', clearFile);
    });

    var statusReady = fetch('/chat/status')
      .then(function (res) { return res.json(); })
      .then(function (data) { applyStatus(data && data.status); return data && data.status; })
      .catch(function () { return null; });

    historyReady = fetch('/chat/history')
      .then(function (res) { return res.json(); })
      .then(function (messages) {
        if (!Array.isArray(messages)) return [];
        messagesDiv.textContent = '';
        messages.forEach(function (msg) {
          appendMessage(msg.message, msg.is_admin, msg.created_at, msg.file_url, msg.file_type);
        });
        scrollToBottom();
        return messages;
      })
      .catch(function () { return []; });

    // হেল্প সেন্টার থেকে ?category=deposit|withdraw দিয়ে এলে সরাসরি ফর্ম খোলে
    var requested = new URLSearchParams(window.location.search).get('category');
    var preset = requested && Object.prototype.hasOwnProperty.call(config.categories || {}, requested)
      && config.categories[requested].form ? requested : null;
    if (preset) openForm(preset);

    // চলমান কথোপকথন বা না-পড়া উত্তর থাকলে চ্যাট, নাহলে আগে মেনু
    Promise.all([statusReady, historyReady]).then(function (results) {
      var messages = results[1];
      openChatBtn.hidden = messages.length === 0;
      var unread = messages.some(function (m) { return m.is_admin && !m.is_read; });
      if (currentView === null) {
        showView(isActiveStatus(results[0]) || unread ? 'chat' : 'menu');
      } else if (unread) {
        surfaceAgentActivity();
      }
    });

    fileInput.addEventListener('change', function () {
      var file = fileInput.files[0];
      if (!file) return;
      selectedFile = file;
      selectedFileType = file.type.indexOf('video') === 0 ? 'video' : 'image';
      filePreview.style.display = 'block';
      previewName.textContent = file.name;
      if (selectedFileType === 'image') {
        previewImg.style.display = 'block';
        previewImg.src = URL.createObjectURL(file);
      } else {
        previewImg.style.display = 'none';
      }
    });

    sendButton.addEventListener('click', sendMessage);
    messageInput.addEventListener('keypress', function (e) {
      if (e.key === 'Enter') sendMessage();
    });

    // ==== টাইপ করার সময় রিয়েল-টাইম ভিজুয়াল ওয়ার্নিং (লাল বর্ডার + মেসেজ) ====
    if (window.attachContentFilter) {
      window.attachContentFilter('#message-input', { submitButton: sendButton });
    }

    // ==== ব্যাকএন্ড (socket.js) থেকে ব্লক হলে ইউজারকে জানানো ====
    socket.on('message_blocked', function (data) {
      chatNotify('⚠️ ' + (data && data.text ? data.text : t('message_blocked', 'মেসেজটি পাঠানো যায়নি।')));
    });

    socket.on('new_message', function (data) {
      if (data.isAdmin) {
        appendMessage(data.message, true, data.createdAt, data.fileUrl, data.fileType);
        scrollToBottom();
        surfaceAgentActivity();
      }
    });

    // অ্যাডমিন accept/resolve করলে (routes/chat.js) রিয়েল-টাইমে ব্যানার/প্যানেল আপডেট
    socket.on('support_status', function (data) {
      var status = data && data.status;
      applyStatus(status);
      if (status === 'connected' && currentView === 'menu') showView('chat');
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
