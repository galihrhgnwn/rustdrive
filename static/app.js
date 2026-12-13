(() => {
  'use strict';

  /* ============ i18n ============ */
  const I18N = {
    en: {
      appName: 'RustDrive', signIn: 'Sign in', signUp: 'Create account',
      identifier: 'Username or email', username: 'Username', email: 'Email', password: 'Password',
      noAccount: "Don't have an account?", hasAccount: 'Already have an account?',
      authSubIn: 'Welcome back, sign in to access your files.',
      authSubUp: 'Create an account to start storing files.',
      logout: 'Log out', upload: 'Upload file', newFolder: 'New folder',
      myFiles: 'My Files', shares: 'Shared links', searchPlaceholder: 'Search files...',
      name: 'Name', size: 'Size', modified: 'Modified', actions: '',
      empty: 'This folder is empty.', emptyHint: 'Upload a file or create a folder to get started.',
      searchEmpty: 'No files match your search.',
      download: 'Download', rename: 'Rename', move: 'Move to...', copy: 'Copy', delete: 'Delete', share: 'Share link',
      revoke: 'Revoke', noShares: 'No share links yet.', noSharesHint: 'Open a file menu and select “Share link”.',
      createShare: 'Create share link', maxDownloads: 'Max downloads (optional)',
      expireDays: 'Expires in (days)', createLink: 'Create link', close: 'Close', cancel: 'Cancel', confirm: 'Confirm',
      copyLink: 'Copy', copied: 'Copied!', linkCreated: 'Share link created',
      renameTitle: 'Rename', newName: 'New name', moveTitle: 'Move to folder', rootFolder: 'Root',
      deleteTitle: 'Delete', deleteConfirm: 'Are you sure you want to delete this? This permanently removes the item and its contents.',
      deleteWarn: 'This cannot be undone.',
      quotaLabel: 'Storage used', of: 'of', free: 'free',
      errors: { generic: 'Something went wrong. Please try again.',
        unauthorized: 'Your session has expired. Please sign in again.',
        invalidInput: 'Please fill in all fields correctly.',
        notFound: 'The item was not found.' },
      createFolder: 'Folder name', folderCreated: 'Folder created', fileUploaded: 'Uploaded',
      renamed: 'Renamed', moved: 'Moved', deleted: 'Deleted', copied: 'Copied',
      confirmText: 'Confirm', cancelText: 'Cancel',
      theme: 'Theme', lang: 'Language',
      noFolder: 'This folder is empty.',
      uploadFailed: 'Upload failed',
    },
    id: {
      appName: 'RustDrive', signIn: 'Masuk', signUp: 'Buat akun',
      identifier: 'Nama pengguna atau email', username: 'Nama pengguna', email: 'Email', password: 'Kata sandi',
      noAccount: 'Belum punya akun?', hasAccount: 'Sudah punya akun?',
      authSubIn: 'Selamat datang kembali, masuk untuk mengakses file Anda.',
      authSubUp: 'Buat akun untuk mulai menyimpan file.',
      logout: 'Keluar', upload: 'Unggah file', newFolder: 'Folder baru',
      myFiles: 'File Saya', shares: 'Tautan dibagikan', searchPlaceholder: 'Cari file...',
      name: 'Nama', size: 'Ukuran', modified: 'Diubah', actions: '',
      empty: 'Folder ini kosong.', emptyHint: 'Unggah file atau buat folder untuk memulai.',
      searchEmpty: 'Tidak ada file yang cocok dengan pencarian Anda.',
      download: 'Unduh', rename: 'Ubah nama', move: 'Pindahkan ke...', copy: 'Salin', delete: 'Hapus', share: 'Bagikan tautan',
      revoke: 'Cabut', noShares: 'Belum ada tautan dibagikan.', noSharesHint: 'Buka menu file dan pilih “Bagikan tautan”.',
      createShare: 'Buat tautan berbagi', maxDownloads: 'Maks. unduhan (opsional)',
      expireDays: 'Kadaluarsa (hari)', createLink: 'Buat tautan', close: 'Tutup', cancel: 'Batal', confirm: 'Konfirmasi',
      copyLink: 'Salin', copied: 'Tersalin!', linkCreated: 'Tautan berbagi dibuat',
      renameTitle: 'Ubah nama', newName: 'Nama baru', moveTitle: 'Pindahkan ke folder', rootFolder: 'Root',
      deleteTitle: 'Hapus', deleteConfirm: 'Yakin ingin menghapus ini? Item beserta isinya akan dihapus permanen.',
      deleteWarn: 'Tindakan ini tidak dapat dibatalkan.',
      quotaLabel: 'Penyimpanan terpakai', of: 'dari', free: 'tersisa',
      errors: { generic: 'Terjadi kesalahan. Silakan coba lagi.',
        unauthorized: 'Sesi Anda berakhir. Silakan masuk kembali.',
        invalidInput: 'Mohon isi semua kolom dengan benar.',
        notFound: 'Item tidak ditemukan.' },
      createFolder: 'Nama folder', folderCreated: 'Folder dibuat', fileUploaded: 'Terunggah',
      renamed: 'Nama diubah', moved: 'Dipindahkan', deleted: 'Dihapus', copied: 'Disalin',
      confirmText: 'Konfirmasi', cancelText: 'Batal',
      theme: 'Tema', lang: 'Bahasa',
      noFolder: 'Folder ini kosong.',
      uploadFailed: 'Unggah gagal',
    }
  };

  let lang = localStorage.getItem('rd_lang') || ((navigator.language || '').toLowerCase().startsWith('id') ? 'id' : 'en');
  let theme = localStorage.getItem('rd_theme') || 'system';

  const state = {
    user: null,
    folder: null,      // current folder id or null for root
    path: [],          // breadcrumb [{id,name}]
    items: [],
    shares: [],
    view: 'files',     // files | shares
    search: null,      // active search term or null
    quota: { used: 0, total: 0 }
  };

  const $ = sel => document.querySelector(sel);
  const app = $('#app');

  function t(key) { return (I18N[lang] || I18N.en)[key] ?? I18N.en[key] ?? key; }
  function errMsg(key) { return ((I18N[lang] || I18N.en).errors || {})[key] ?? I18N.en.errors[key] ?? t('errors.generic'); }

  function esc(s) {
    return String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  }

  function getCookie(name) {
    const m = document.cookie.match(new RegExp('(?:^|; )' + name.replace(/([.$?*|{}()\[\]\\\/+^])/g, '\\$1') + '=([^;]*)'));
    return m ? decodeURIComponent(m[1]) : null;
  }

  function applyTheme() {
    let actual = theme;
    if (theme === 'system') {
      actual = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
    }
    document.documentElement.dataset.theme = actual;
  }
  applyTheme();

  function cycleTheme() {
    theme = theme === 'system' ? 'dark' : theme === 'dark' ? 'light' : 'system';
    localStorage.setItem('rd_theme', theme);
    applyTheme();
    render();
  }

  function cycleLang() {
    lang = lang === 'en' ? 'id' : 'en';
    localStorage.setItem('rd_lang', lang);
    render();
  }

  function themeLabel() {
    return theme === 'system' ? '🌓' : theme === 'dark' ? '🌙' : '☀️';
  }

  /* ============ API ============ */
  async function api(path, opts = {}) {
    const headers = Object.assign({}, opts.headers);
    const init = Object.assign({}, opts, { headers, credentials: 'same-origin' });
    if (opts.json !== undefined) {
      headers['Content-Type'] = 'application/json';
      init.body = JSON.stringify(opts.json);
    }
    if (opts.method && opts.method !== 'GET') {
      const csrf = getCookie('csrf');
      if (csrf) headers['X-CSRF-Token'] = csrf;
    }
    const res = await fetch(path, init);
    if (res.status === 204) return null;
    let data = null;
    try { data = await res.json(); } catch (_) {}
    if (!res.ok) {
      const msg = data && data.error ? data.error : res.status === 401 ? errMsg('unauthorized') : errMsg('generic');
      const err = new Error(msg);
      err.status = res.status;
      throw err;
    }
    return data;
  }

  /* ============ helpers ============ */
  function formatBytes(bytes) {
    if (bytes == null) return '—';
    if (bytes < 1024) return bytes + ' B';
    const units = ['KB', 'MB', 'GB', 'TB'];
    let v = bytes, i = -1;
    do { v /= 1024; i++; } while (v >= 1024 && i < units.length - 1);
    return v.toFixed(1) + ' ' + units[i];
  }

  function formatDate(iso) {
    if (!iso) return '—';
    try {
      return new Intl.DateTimeFormat(lang === 'id' ? 'id-ID' : 'en-US', { dateStyle: 'medium' }).format(new Date(iso));
    } catch (_) { return iso; }
  }

  function fileIcon(name, mime) {
    if (mime && mime.startsWith('image/')) return '🖼️';
    if (mime && mime.startsWith('video/')) return '🎬';
    if (mime && mime.startsWith('audio/')) return '🎵';
    const ext = (name.split('.').pop() || '').toLowerCase();
    const map = { pdf: '📄', zip: '📦', rar: '📦', '7z': '📦', tar: '📦', gz: '📦', doc: '📝', docx: '📝', txt: '📄', md: '📄', xls: '📊', xlsx: '📊', ppt: '📽️', pptx: '📽️', mp3: '🎵', wav: '🎵', mp4: '🎬', avi: '🎬', jpg: '🖼️', jpeg: '🖼️', png: '🖼️', gif: '🖼️', webp: '🖼️', svg: '🖼️' };
    return map[ext] || '📄';
  }

  function toast(msg, kind = 'info') {
    const el = document.createElement('div');
    el.className = 'toast ' + (kind === 'error' ? 'error' : kind === 'success' ? 'success' : '');
    el.textContent = msg;
    $('#toasts').appendChild(el);
    setTimeout(() => { el.style.opacity = '0'; el.style.transition = 'opacity .3s'; }, 2600);
    setTimeout(() => el.remove(), 3000);
  }

  function openModal(html) {
    closeModal();
    const ov = document.createElement('div');
    ov.className = 'overlay';
    ov.innerHTML = html;
    ov.addEventListener('click', e => { if (e.target === ov) closeModal(); });
    document.body.appendChild(ov);
    const first = ov.querySelector('input, select');
    if (first) setTimeout(() => first.focus(), 30);
    return ov;
  }

  function closeModal() {
    const ov = document.querySelector('.overlay');
    if (ov) ov.remove();
  }

  function confirmModal(title, message, confirmLabel, danger) {
    return new Promise(resolve => {
      const ov = openModal(`
        <div class="modal">
          <h2>${esc(title)}</h2>
          <p style="color:var(--text-dim);font-size:14px;line-height:1.6">${esc(message)}</p>
          <div class="modal-actions">
            <button class="btn btn-ghost" data-close>${esc(t('cancelText'))}</button>
            <button class="btn ${danger ? 'btn-danger' : 'btn-primary'}" data-ok>${esc(confirmLabel)}</button>
          </div>
        </div>`);
      ov.querySelector('[data-close]').onclick = () => { closeModal(); resolve(false); };
      ov.querySelector('[data-ok]').onclick = () => { closeModal(); resolve(true); };
    });
  }

  function inputModal(title, label, value = '') {
    return new Promise(resolve => {
      const ov = openModal(`
        <div class="modal">
          <h2>${esc(title)}</h2>
          <div class="field">
            <label>${esc(label)}</label>
            <input id="modal-input" value="${esc(value)}" maxlength="255">
          </div>
          <div class="modal-actions">
            <button class="btn btn-ghost" data-close>${esc(t('cancelText'))}</button>
            <button class="btn btn-primary" data-ok>${esc(t('confirmText'))}</button>
          </div>
        </div>`);
      const input = ov.querySelector('#modal-input');
      const done = val => { closeModal(); resolve(val); };
      ov.querySelector('[data-close]').onclick = () => done(null);
      ov.querySelector('[data-ok]').onclick = () => done(input.value.trim());
      input.addEventListener('keydown', e => { if (e.key === 'Enter') done(input.value.trim()); });
    });
  }

  /* ============ rendering ============ */
  async function init() {
    try {
      const data = await api('/api/me');
      state.user = data.user;
      state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
      await loadBrowse(null);
    } catch (e) {
      state.user = null;
    }
    render();
  }

  function render() {
    if (!state.user) { renderAuth(); return; }
    renderApp();
  }

  function renderAuth() {
    let mode = 'login';
    app.innerHTML = `
      <div class="auth-wrap">
        <div class="auth-card">
          <div class="brand"><span class="logo">◆</span> ${esc(t('appName'))}</div>
          <h1 id="auth-title">${esc(t('signIn'))}</h1>
          <p class="auth-sub" id="auth-sub">${esc(t('authSubIn'))}</p>
          <form id="auth-form">
            <div class="field" id="username-field" style="display:none">
              <label>${esc(t('username'))}</label>
              <input id="auth-username" autocomplete="username" maxlength="32">
            </div>
            <div class="field">
              <label id="identifier-label">${esc(t('identifier'))}</label>
              <input id="auth-identifier" autocomplete="username" maxlength="255">
            </div>
            <div class="field">
              <label>${esc(t('email'))}</label>
              <input id="auth-email" type="email" autocomplete="email" maxlength="255" style="display:none">
            </div>
            <div class="field">
              <label>${esc(t('password'))}</label>
              <input id="auth-password" type="password" autocomplete="current-password" maxlength="128">
            </div>
            <div class="form-error" id="auth-error"></div>
            <button class="btn btn-primary btn-block" type="submit">${esc(t('signIn'))}</button>
          </form>
          <div class="auth-alt">
            <span id="auth-alt-text">${esc(t('noAccount'))}</span>
            <button id="auth-toggle" type="button">${esc(t('signUp'))}</button>
          </div>
          <div style="display:flex;justify-content:center;gap:8px;margin-top:18px">
            <button class="icon-btn" id="theme-btn" title="${esc(t('theme'))}">${themeLabel()}</button>
            <button class="icon-btn" id="lang-btn" title="${esc(t('lang'))}">${lang === 'en' ? 'EN' : 'ID'}</button>
          </div>
        </div>
      </div>`;

    const form = $('#auth-form');
    const errorEl = $('#auth-error');
    const toggle = $('#auth-toggle');
    const altText = $('#auth-alt-text');
    const title = $('#auth-title');
    const sub = $('#auth-sub');
    const idField = $('#username-field');
    const idInput = $('#auth-username');
    const emailInput = $('#auth-email');
    const identInput = $('#auth-identifier');
    const passInput = $('#auth-password');
    const identLabel = $('#identifier-label');

    function setMode(m) {
      mode = m;
      const up = mode === 'register';
      title.textContent = t(up ? 'signUp' : 'signIn');
      sub.textContent = t(up ? 'authSubUp' : 'authSubIn');
      toggle.textContent = t(up ? 'signIn' : 'signUp');
      altText.textContent = t(up ? 'hasAccount' : 'noAccount');
      idField.style.display = up ? '' : 'none';
      emailInput.style.display = up ? '' : 'none';
      identLabel.textContent = t(up ? 'username' : 'identifier');
      identInput.style.display = up ? 'none' : '';
      passInput.autocomplete = up ? 'new-password' : 'current-password';
      errorEl.textContent = '';
      form.querySelector('button[type=submit]').textContent = t(up ? 'signUp' : 'signIn');
    }

    toggle.onclick = () => setMode(mode === 'login' ? 'register' : 'login');
    $('#theme-btn').onclick = cycleTheme;
    $('#lang-btn').onclick = () => { cycleLang(); };

    form.onsubmit = async e => {
      e.preventDefault();
      errorEl.textContent = '';
      const password = passInput.value;
      try {
        if (mode === 'register') {
          const username = idInput.value.trim();
          const email = emailInput.value.trim();
          if (!username || !email || !password) throw new Error(t('errors.invalidInput'));
          const data = await api('/api/auth/register', { method: 'POST', json: { username, email, password } });
          state.user = data.user;
          state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
        } else {
          const identifier = identInput.value.trim();
          if (!identifier || !password) throw new Error(t('errors.invalidInput'));
          const data = await api('/api/auth/login', { method: 'POST', json: { identifier, password } });
          state.user = data.user;
          state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
        }
        await loadBrowse(null);
        render();
      } catch (err) {
        errorEl.textContent = err.message;
      }
    };
  }

  async function loadBrowse(folderId) {
    const q = folderId ? `?folder_id=${folderId}` : '';
    const data = await api('/api/browse' + q);
    state.folder = folderId;
    state.items = data.items;
    state.path = data.path || [];
    state.quota = data.quota || state.quota;
    state.view = 'files';
    state.search = null;
  }

  async function loadShares() {
    const data = await api('/api/shares');
    state.shares = data.shares || [];
    state.view = 'shares';
    state.search = null;
  }

  function renderApp() {
    const quotaPct = state.quota.total ? Math.min(100, Math.round(state.quota.used / state.quota.total * 100)) : 0;
    const quotaLeft = Math.max(0, state.quota.total - state.quota.used);
    app.innerHTML = `
      <div class="topbar">
        <div class="brand"><span class="logo">◆</span> ${esc(t('appName'))}</div>
        <div class="search">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>
          <input id="search-input" placeholder="${esc(t('searchPlaceholder'))}" value="${state.search ? esc(state.search) : ''}">
        </div>
        <div class="top-actions">
          <button class="icon-btn" id="theme-btn" title="${esc(t('theme'))}">${themeLabel()}</button>
          <button class="icon-btn" id="lang-btn" title="${esc(t('lang'))}">${lang === 'en' ? 'EN' : 'ID'}</button>
          <div class="user-chip"><span class="avatar">${esc(state.user.username.slice(0, 1).toUpperCase())}</span><span class="name">${esc(state.user.username)}</span></div>
          <button class="btn btn-ghost" id="logout-btn" style="padding:8px 14px">${esc(t('logout'))}</button>
        </div>
      </div>
      <div class="layout">
        <aside class="sidebar">
          <button class="btn btn-primary" id="new-folder-btn">➕ ${esc(t('newFolder'))}</button>
          <button class="btn btn-ghost" id="upload-btn">⬆️ ${esc(t('upload'))}</button>
          <div style="height:8px"></div>
          <div class="nav-item ${state.view === 'files' ? 'active' : ''}" data-nav="files">📁 ${esc(t('myFiles'))}</div>
          <div class="nav-item ${state.view === 'shares' ? 'active' : ''}" data-nav="shares">🔗 ${esc(t('shares'))}</div>
          <div class="quota">
            <div style="font-size:13px;font-weight:600">${esc(t('quotaLabel'))}</div>
            <div class="quota-bar"><div class="quota-fill" style="width:${quotaPct}%"></div></div>
            <div class="quota-label">${esc(formatBytes(state.quota.used))} ${esc(t('of'))} ${esc(formatBytes(state.quota.total))} · ${esc(formatBytes(quotaLeft))} ${esc(t('free'))}</div>
          </div>
        </aside>
        <main class="main" id="main">
          ${state.view === 'shares' ? renderSharesView() : renderFilesView()}
        </main>
      </div>`;

    $('#theme-btn').onclick = cycleTheme;
    $('#lang-btn').onclick = cycleLang;
    $('#logout-btn').onclick = async () => {
      try { await api('/api/auth/logout', { method: 'POST' }); } catch (_) {}
      state.user = null;
      render();
    };
    $('#new-folder-btn').onclick = onNewFolder;
    $('#upload-btn').onclick = () => $('#file-input').click();
    $('#file-input').onchange = e => {
      const files = Array.from(e.target.files || []);
      e.target.value = '';
      files.forEach(uploadFile);
    };
    document.querySelectorAll('[data-nav]').forEach(el => {
      el.onclick = async () => {
        if (el.dataset.nav === 'shares') {
          try { await loadShares(); } catch (e) { toast(e.message, 'error'); }
        } else {
          try { await loadBrowse(null); } catch (e) { toast(e.message, 'error'); }
        }
        render();
      };
    });

    const mainEl = $('#main');
    // drag & drop upload
    ['dragenter', 'dragover'].forEach(ev => mainEl.addEventListener(ev, e => {
      e.preventDefault(); mainEl.classList.add('drop');
    }));
    ['dragleave', 'drop'].forEach(ev => mainEl.addEventListener(ev, e => { e.preventDefault(); mainEl.classList.remove('drop'); }));
    mainEl.addEventListener('drop', e => {
      const files = Array.from(e.dataTransfer.files || []);
      if (files.length) files.forEach(uploadFile);
    });

    const searchInput = $('#search-input');
    let timer = null;
    searchInput.addEventListener('input', () => {
      clearTimeout(timer);
      timer = setTimeout(() => onSearch(searchInput.value), 350);
    });
    searchInput.addEventListener('keydown', e => { if (e.key === 'Enter') onSearch(searchInput.value); });

    wireRows();
  }

  function renderFilesView() {
    const crumbs = state.path.map((p, i) => {
      const last = i === state.path.length - 1;
      const isRoot = p.id == null;
      if (last) return `<span class="current">${esc(p.name)}</span>`;
      return `<button data-crumb="${p.id}">${esc(p.name)}</button>`;
    });
    const crumbsHtml = `
      <button data-crumb="">${esc(t('myFiles'))}</button>
      ${state.path.length ? '<span class="sep">/</span>' : ''}
      ${crumbs.join('<span class="sep">/</span>')}`;

    if (state.search !== null) {
      return `<div class="crumbs">${crumbsHtml.slice(0, 0)}</div>` + renderSearchResults();
    }

    if (!state.items.length) {
      return `
        <div class="crumbs">${crumbsHtml}</div>
        <div class="panel"><div class="empty">
          <div class="big">🗂️</div>
          <h3>${esc(t('empty'))}</h3>
          <p>${esc(t('emptyHint'))}</p>
        </div></div>`;
    }

    const rows = state.items.map(node => {
      const isFolder = node.kind === 'folder';
      const icon = isFolder ? '📁' : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row" data-id="${node.id}" data-kind="${node.kind}">
          <div class="file-main">
            <span class="file-icon">${icon}</span>
            <span class="file-name">${esc(node.name)}</span>
          </div>
          <div class="file-size">${isFolder ? '—' : esc(formatBytes(node.size_bytes))}</div>
          <div class="file-date">${esc(formatDate(node.updated_at))}</div>
          <div class="file-actions">
            <button class="icon-btn row-menu-btn" data-menu="${node.id}" title="${esc(t('actions'))}">⋯</button>
            <div class="row-menu" data-menu-panel="${node.id}">
              ${isFolder ? '' : `<button data-action="download" data-id="${node.id}">⬇️ ${esc(t('download'))}</button>`}
              <button data-action="rename" data-id="${node.id}">✏️ ${esc(t('rename'))}</button>
              <button data-action="move" data-id="${node.id}">📂 ${esc(t('move'))}</button>
              <button data-action="copy" data-id="${node.id}">📋 ${esc(t('copy'))}</button>
              ${isFolder ? '' : `<button data-action="share" data-id="${node.id}">🔗 ${esc(t('share'))}</button>`}
              <button class="danger" data-action="delete" data-id="${node.id}">🗑️ ${esc(t('delete'))}</button>
            </div>
          </div>
        </div>`;
    }).join('');

    return `
      <div class="crumbs">${crumbsHtml}</div>
      <div class="panel">
        <div class="table-head">
          <div>${esc(t('name'))}</div>
          <div class="col-size">${esc(t('size'))}</div>
          <div>${esc(t('modified'))}</div>
          <div></div>
        </div>
        ${rows}
      </div>`;
  }

  function renderSearchResults() {
    if (!state.items.length) {
      return `<div class="panel"><div class="empty"><div class="big">🔍</div><h3>${esc(t('searchEmpty'))}</h3></div></div>`;
    }
    const rows = state.items.map(node => {
      const icon = node.kind === 'folder' ? '📁' : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row" data-id="${node.id}" data-kind="${node.kind}">
          <div class="file-main"><span class="file-icon">${icon}</span><span class="file-name">${esc(node.name)}</span></div>
          <div class="file-size">${node.kind === 'folder' ? '—' : esc(formatBytes(node.size_bytes))}</div>
          <div class="file-date">${esc(formatDate(node.updated_at))}</div>
          <div class="file-actions">
            <button class="icon-btn row-menu-btn" data-menu="${node.id}">⋯</button>
            <div class="row-menu" data-menu-panel="${node.id}">
              ${node.kind === 'folder' ? '' : `<button data-action="download" data-id="${node.id}">⬇️ ${esc(t('download'))}</button>`}
              <button data-action="copy" data-id="${node.id}">📋 ${esc(t('copy'))}</button>
              ${node.kind === 'folder' ? '' : `<button data-action="share" data-id="${node.id}">🔗 ${esc(t('share'))}</button>`}
              <button class="danger" data-action="delete" data-id="${node.id}">🗑️ ${esc(t('delete'))}</button>
            </div>
          </div>
        </div>`;
    }).join('');
    return `
      <div class="panel">
        <div class="table-head"><div>${esc(t('name'))}</div><div class="col-size">${esc(t('size'))}</div><div>${esc(t('modified'))}</div><div></div></div>
        ${rows}
      </div>`;
  }

  function renderSharesView() {
    if (!state.shares.length) {
      return `<div class="panel"><div class="empty"><div class="big">🔗</div><h3>${esc(t('noShares'))}</h3><p>${esc(t('noSharesHint'))}</p></div></div>`;
    }
    const rows = state.shares.map(sh => {
      const left = sh.max_downloads == null ? '∞' : Math.max(0, sh.max_downloads - sh.download_count);
      const expire = sh.expires_at ? formatDate(sh.expires_at) : '—';
      return `
        <div class="share-row">
          <div class="share-name">${esc(sh.file_name)}</div>
          <div class="share-url"><a href="${esc(sh.url)}" target="_blank" rel="noopener">${esc(sh.url)}</a></div>
          <div class="share-meta">${sh.download_count} / ${left} · ${esc(expire)}</div>
          <div class="share-actions">
            <button class="btn btn-ghost" style="padding:7px 12px;font-size:13px" data-copy="${esc(sh.url)}">${esc(t('copyLink'))}</button>
            <button class="btn btn-danger" style="padding:7px 12px;font-size:13px" data-revoke="${esc(sh.token)}">${esc(t('revoke'))}</button>
          </div>
        </div>`;
    }).join('');
    return `
      <div class="panel">
        <div class="table-head" style="grid-template-columns:minmax(0,1fr) 180px 160px 170px">
          <div>${esc(t('name'))}</div><div>${esc(t('share'))}</div><div>${esc(t('actions'))}</div><div></div>
        </div>
        ${rows}
      </div>`;
  }

  function wireRows() {
    // close any open menus when clicking elsewhere
    document.addEventListener('click', e => {
      if (!e.target.closest('.row-menu-btn') && !e.target.closest('.row-menu')) {
        document.querySelectorAll('.row-menu.open').forEach(m => m.classList.remove('open'));
      }
    });

    $('#main').onclick = async e => {
      const menuBtn = e.target.closest('.row-menu-btn');
      if (menuBtn) {
        e.stopPropagation();
        const id = menuBtn.dataset.menu;
        const panel = document.querySelector(`[data-menu-panel="${id}"]`);
        const wasOpen = panel && panel.classList.contains('open');
        document.querySelectorAll('.row-menu.open').forEach(m => m.classList.remove('open'));
        if (panel && !wasOpen) panel.classList.add('open');
        return;
      }

      const actionBtn = e.target.closest('[data-action]');
      if (actionBtn) {
        e.stopPropagation();
        const id = Number(actionBtn.dataset.id);
        const action = actionBtn.dataset.action;
        document.querySelectorAll('.row-menu.open').forEach(m => m.classList.remove('open'));
        if (action === 'download') {
          window.location.href = `/api/nodes/${id}/download`;
        } else if (action === 'rename') await onRename(id);
        else if (action === 'move') await onMove(id);
        else if (action === 'copy') await onCopy(id);
        else if (action === 'delete') await onDelete(id);
        else if (action === 'share') await onShare(id);
        return;
      }

      const row = e.target.closest('.file-row');
      if (row && row.dataset.kind === 'folder' && state.search === null) {
        const id = Number(row.dataset.id);
        try {
          await loadBrowse(id);
          render();
        } catch (err) { toast(err.message, 'error'); }
        return;
      }

      const crumb = e.target.closest('[data-crumb]');
      if (crumb) {
        const id = crumb.dataset.crumb === '' ? null : Number(crumb.dataset.crumb);
        try {
          await loadBrowse(id);
          render();
        } catch (err) { toast(err.message, 'error'); }
      }

      const copyBtn = e.target.closest('[data-copy]');
      if (copyBtn) {
        try {
          const url = new URL(copyBtn.dataset.copy, window.location.origin).href;
          await navigator.clipboard.writeText(url);
          toast(t('copied'), 'success');
        } catch (_) { toast(t('errors.generic'), 'error'); }
      }

      const revokeBtn = e.target.closest('[data-revoke]');
      if (revokeBtn) {
        const ok = await confirmModal(t('deleteTitle'), t('deleteConfirm'), t('revoke'), true);
        if (!ok) return;
        try {
          await api('/api/shares/' + revokeBtn.dataset.revoke, { method: 'DELETE' });
          await loadShares();
          render();
          toast(t('deleted'), 'success');
        } catch (err) { toast(err.message, 'error'); }
      }
    };
  }

  /* ============ actions ============ */
  async function onSearch(q) {
    const term = q.trim();
    if (!term) {
      if (state.search !== null) { state.search = null; try { await loadBrowse(state.folder); } catch (_) {} render(); }
      return;
    }
    try {
      const data = await api('/api/search?q=' + encodeURIComponent(term));
      state.search = term;
      state.items = data.items || [];
      render();
    } catch (err) { toast(err.message, 'error'); }
  }

  async function onNewFolder() {
    const name = await inputModal(t('createFolder'), t('createFolder'));
    if (!name) return;
    try {
      await api('/api/folders', { method: 'POST', json: { name, parent_id: state.folder } });
      await loadBrowse(state.folder);
      render();
      toast(t('folderCreated'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  async function uploadFile(file) {
    const fd = new FormData();
    fd.append('file', file);
    try {
      const csrf = getCookie('csrf');
      const headers = {};
      if (csrf) headers['X-CSRF-Token'] = csrf;
      const res = await fetch('/api/files', { method: 'POST', body: fd, headers, credentials: 'same-origin' });
      let data = null;
      try { data = await res.json(); } catch (_) {}
      if (!res.ok) throw new Error(data && data.error ? data.error : t('uploadFailed'));
      toast(`${t('fileUploaded')}: ${file.name}`, 'success');
      if (state.search === null) {
        await loadBrowse(state.folder);
        render();
      }
    } catch (err) { toast(err.message, 'error'); }
  }

  async function onRename(id) {
    const item = state.items.find(n => n.id === id);
    if (!item) return;
    const name = await inputModal(t('renameTitle'), t('newName'), item.name);
    if (!name) return;
    try {
      await api(`/api/nodes/${id}`, { method: 'PATCH', json: { name } });
      if (state.search === null) await loadBrowse(state.folder); else await onSearch(state.search);
      render();
      toast(t('renamed'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  async function collectFolders(parentId, depth, out) {
    const q = parentId ? `?folder_id=${parentId}` : '';
    const data = await api('/api/browse' + q);
    for (const item of data.items) {
      if (item.kind === 'folder') {
        out.push({ id: item.id, name: item.name, depth });
        await collectFolders(item.id, depth + 1, out);
      }
    }
  }

  async function onMove(id) {
    const item = state.items.find(n => n.id === id);
    if (!item) return;
    const folders = [];
    try { await collectFolders(null, 0, folders); } catch (err) { toast(err.message, 'error'); return; }
    const options = [
      `<option value="">${esc(t('rootFolder'))}</option>`,
      ...folders.map(f => `<option value="${f.id}">${'&nbsp;'.repeat(f.depth * 2)}${esc(f.name)}</option>`)
    ].join('');
    openModal(`
      <div class="modal">
        <h2>${esc(t('moveTitle'))}</h2>
        <div class="field"><select id="move-select" style="width:100%;padding:11px 14px;border:1px solid var(--border);border-radius:10px;background:var(--surface-2);outline:none">${options}</select></div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('cancelText'))}</button>
          <button class="btn btn-primary" data-ok>${esc(t('confirmText'))}</button>
        </div>
      </div>`);
    const ov = document.querySelector('.overlay');
    const sel = ov.querySelector('#move-select');
    ov.querySelector('[data-close]').onclick = closeModal;
    ov.querySelector('[data-ok]').onclick = async () => {
      closeModal();
      const target = sel.value === '' ? 0 : Number(sel.value);
      try {
        await api(`/api/nodes/${id}`, { method: 'PATCH', json: { parent_id: target } });
        if (state.search === null) await loadBrowse(state.folder); else await onSearch(state.search);
        render();
        toast(t('moved'), 'success');
      } catch (err) { toast(err.message, 'error'); }
    };
  }

  async function onCopy(id) {
    try {
      await api(`/api/nodes/${id}/copy`, { method: 'POST' });
      if (state.search === null) await loadBrowse(state.folder); else await onSearch(state.search);
      render();
      toast(t('copied'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  async function onDelete(id) {
    const item = state.items.find(n => n.id === id);
    const name = item ? item.name : '';
    const ok = await confirmModal(t('deleteTitle'), `${t('deleteConfirm')}\n\n“${name}”\n\n${t('deleteWarn')}`, t('confirmText'), true);
    if (!ok) return;
    try {
      await api(`/api/nodes/${id}`, { method: 'DELETE' });
      if (state.search === null) await loadBrowse(state.folder); else await onSearch(state.search);
      render();
      toast(t('deleted'), 'success');
    } catch (err) { toast(err.message, 'error'); }
  }

  async function onShare(id) {
    const item = state.items.find(n => n.id === id);
    if (!item) return;
    openModal(`
      <div class="modal">
        <h2>${esc(t('createShare'))}</h2>
        <p style="color:var(--text-dim);font-size:14px;word-break:break-all;margin-bottom:14px">${esc(item.name)}</p>
        <div class="field">
          <label>${esc(t('maxDownloads'))}</label>
          <input id="share-max" type="number" min="1" placeholder="∞">
        </div>
        <div class="field">
          <label>${esc(t('expireDays'))}</label>
          <input id="share-days" type="number" min="1" max="3650" value="30">
        </div>
        <div id="share-result-box"></div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
          <button class="btn btn-primary" id="share-create">${esc(t('createLink'))}</button>
        </div>
      </div>`);
    const ov = document.querySelector('.overlay');
    ov.querySelector('[data-close]').onclick = closeModal;
    ov.querySelector('#share-create').onclick = async () => {
      const maxRaw = ov.querySelector('#share-max').value.trim();
      const daysRaw = ov.querySelector('#share-days').value.trim();
      const body = { expires_days: Number(daysRaw) || 30 };
      if (maxRaw) body.max_downloads = Number(maxRaw);
      try {
        const data = await api(`/api/nodes/${id}/share`, { method: 'POST', json: body });
        const url = data.share.url;
        ov.querySelector('#share-result-box').innerHTML = `
          <div class="share-result">
            <input readonly value="${esc(url)}">
            <button class="btn btn-ghost" style="padding:6px 12px" id="copy-share">${esc(t('copyLink'))}</button>
          </div>`;
        ov.querySelector('#copy-share').onclick = async () => {
          try {
            const abs = new URL(url, window.location.origin).href;
            await navigator.clipboard.writeText(abs);
            toast(t('copied'), 'success');
          } catch (_) { toast(t('errors.generic'), 'error'); }
        };
        toast(t('linkCreated'), 'success');
      } catch (err) { toast(err.message, 'error'); }
    };
  }

  init().catch(() => render());
})();
