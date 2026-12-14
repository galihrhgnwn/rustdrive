/* RustDrive Admin SPA - vanilla JS, dark theme. */
(function () {
  'use strict';

  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));

  const state = {
    me: null,
    view: 'dashboard',
    crumb: [],
    loading: false,
    users: { items: [], total: 0, page: 1, per_page: 20 },
    sessions: { items: [], total: 0, online: 0, idle: 0, offline: 0 },
    storage: null,
    shares: { items: [], total: 0, page: 1, per_page: 20 },
    audit: { items: [], total: 0, page: 1, per_page: 25 },
    settings: null,
    health: null,
    security: null,
    notifications: [],
    chartRange: '7d',
    notifTimer: null,
    autoRefresh: null,
  };

  /* ---------------- helpers ---------------- */

  function esc(s) {
    return String(s == null ? '' : s)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  function csrf() {
    const m = document.cookie.match(/csrf=([^;]+)/);
    return m ? m[1] : '';
  }

  async function api(path, opts = {}) {
    const headers = { 'Content-Type': 'application/json', ...(opts.headers || {}) };
    if (opts.method && opts.method !== 'GET') headers['X-CSRF-Token'] = csrf();
    let body;
    if (opts.json !== undefined) body = JSON.stringify(opts.json);
    const res = await fetch(path, { method: opts.method || 'GET', headers, body, credentials: 'same-origin' });
    if (res.status === 204) return null;
    let data = null;
    const ct = res.headers.get('content-type') || '';
    if (ct.includes('application/json')) {
      try { data = await res.json(); } catch (_) { data = null; }
    }
    if (!res.ok) {
      const msg = (data && (data.error || data.message)) || 'Request failed (' + res.status + ')';
      const err = new Error(msg);
      err.status = res.status;
      err.code = data && data.code;
      throw err;
    }
    return data;
  }

  function fmtBytes(n) {
    if (n == null || n < 0) return '∞';
    if (n >= 1 << 30) return (n / (1 << 30)).toFixed(2) + ' GB';
    if (n >= 1 << 20) return (n / (1 << 20)).toFixed(1) + ' MB';
    if (n >= 1 << 10) return (n / (1 << 10)).toFixed(1) + ' KB';
    return n + ' B';
  }

  function timeAgo(ts) {
    if (!ts) return '—';
    const t = typeof ts === 'string' ? new Date(ts).getTime() / 1000 : ts;
    const diff = Date.now() / 1000 - t;
    if (diff < 60) return 'just now';
    if (diff < 3600) return Math.floor(diff / 60) + 'm ago';
    if (diff < 86400) return Math.floor(diff / 3600) + 'h ago';
    if (diff < 86400 * 30) return Math.floor(diff / 86400) + 'd ago';
    return new Date(t * 1000).toLocaleDateString();
  }

  function fmtDate(ts) {
    if (!ts) return '—';
    const d = typeof ts === 'string' ? new Date(ts) : new Date(ts * 1000);
    return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
  }

  function icon(name, cls) {
    return '<img class="icn' + (cls ? ' ' + cls : '') + '" src="https://unpkg.com/lucide-static@1.44.0/icons/' + name + '.svg" alt="">';
  }

  function toast(msg, type) {
    const root = $('#toast-root');
    const el = document.createElement('div');
    el.className = 'toast' + (type ? ' ' + type : '');
    el.textContent = msg;
    root.appendChild(el);
    setTimeout(() => { el.style.opacity = '0'; el.style.transition = 'opacity .3s'; }, 2600);
    setTimeout(() => el.remove(), 3000);
  }

  function modal(title, bodyHtml, actionsHtml) {
    const root = $('#modal-root');
    root.innerHTML =
      '<div class="overlay"><div class="modal"><h3>' + esc(title) + '</h3>' +
      bodyHtml + '<div class="modal-actions">' + (actionsHtml || '') + '</div></div></div>';
    const ov = $('.overlay', root);
    ov.addEventListener('click', e => { if (e.target === ov) closeModal(); });
    return ov;
  }

  function closeModal() {
    const root = $('#modal-root');
    if (root.children.length) root.innerHTML = '';
  }

  function confirmModal(title, message, okLabel, danger) {
    return new Promise(resolve => {
      const ov = modal(title, '<p>' + esc(message) + '</p>',
        '<button class="btn btn-ghost" data-close>Cancel</button>' +
        '<button class="btn ' + (danger ? 'btn-danger' : 'btn-primary') + '" data-ok>' + esc(okLabel) + '</button>');
      ov.querySelector('[data-close]').onclick = () => { closeModal(); resolve(false); };
      ov.querySelector('[data-ok]').onclick = () => { closeModal(); resolve(true); };
    });
  }

  function promptModal(title, label, opts) {
    return new Promise(resolve => {
      const ov = modal(title,
        '<div class="field"><label>' + esc(label) + '</label><input id="modal-input" type="' + (opts.type || 'text') + '"></div>',
        '<button class="btn btn-ghost" data-close>Cancel</button>' +
        '<button class="btn btn-primary" data-ok>' + esc(opts.okLabel || 'Save') + '</button>');
      const input = $('#modal-input', ov);
      ov.querySelector('[data-close]').onclick = () => { closeModal(); resolve(null); };
      ov.querySelector('[data-ok]').onclick = () => { closeModal(); resolve(input.value.trim()); };
      input.focus();
    });
  }

  function avatarMark(name, size) {
    const initial = (name || '?').charAt(0).toUpperCase();
    return '<span class="avatar" style="width:' + size + 'px;height:' + size + 'px">' + esc(initial) + '</span>';
  }

  /* ---------------- sidebar / nav ---------------- */

  const NAV_GROUPS = [
    { label: 'Overview', items: [{ id: 'dashboard', label: 'Dashboard', icon: 'layout-dashboard' }] },
    { label: 'Management', items: [
      { id: 'users', label: 'Users', icon: 'users' },
      { id: 'sessions', label: 'Active Sessions', icon: 'activity' },
      { id: 'storage', label: 'Storage', icon: 'hard-drive' },
      { id: 'shared', label: 'Shared Links', icon: 'link' },
    ]},
    { label: 'Monitoring', items: [
      { id: 'audit', label: 'Audit Logs', icon: 'scroll-text' },
      { id: 'system', label: 'System Health', icon: 'heart-pulse' },
      { id: 'security', label: 'Security Center', icon: 'shield-check' },
    ]},
    { label: 'Configuration', items: [
      { id: 'settings', label: 'Settings', icon: 'settings' },
    ]},
  ];

  function canAccess(view) {
    if (state.me.role === 'super_admin') return true;
    if (view === 'settings' || view === 'security') return false;
    return true;
  }

  function renderSidebar() {
    const nav = $('#side-nav');
    nav.innerHTML = '';
    for (const group of NAV_GROUPS) {
      const visible = group.items.filter(i => canAccess(i.id));
      if (!visible.length) continue;
      const g = document.createElement('div');
      g.className = 'nav-group';
      g.innerHTML = '<div class="nav-group-label">' + esc(group.label) + '</div>';
      for (const item of visible) {
        const b = document.createElement('button');
        b.className = 'nav-link' + (state.view === item.id ? ' active' : '');
        b.dataset.nav = item.id;
        b.innerHTML = icon(item.icon) + '<span>' + esc(item.label) + '</span>';
        b.onclick = () => navigate(item.id);
        g.appendChild(b);
      }
      nav.appendChild(g);
    }
  }

  function renderTopbar() {
    $('#admin-name').textContent = state.me.username;
    $('#admin-name-lg').textContent = state.me.username;
    $('#admin-role').textContent = state.me.role.replace('_', ' ');
    $('#admin-avatar').innerHTML = avatarMark(state.me.username, 26);
    $('#admin-avatar-lg').innerHTML = avatarMark(state.me.username, 40);
    const crumb = $('#crumb');
    crumb.innerHTML = '<span>' + esc(state.crumb[0] || 'Overview') + '</span>';
    for (let i = 1; i < state.crumb.length; i++) {
      crumb.insertAdjacentHTML('beforeend', '<span class="sep">/</span><span>' + esc(state.crumb[i]) + '</span>');
    }
  }

  function setCrumb(...parts) {
    state.crumb = parts;
    renderTopbar();
  }

  /* ---------------- router ---------------- */

  async function navigate(view, params) {
    if (!canAccess(view)) {
      toast('Access denied for your role', 'error');
      return;
    }
    state.view = view;
    state.params = params || {};
    clearInterval(state.autoRefresh);
    renderSidebar();
    renderTopbar();
    $('#main').innerHTML = '<div class="skel-row" style="grid-template-columns:1fr"><div class="skeleton" style="height:18px"></div></div>';
    try {
      await renderView(view);
    } catch (err) {
      $('#main').innerHTML = '<div class="panel"><div class="empty-state"><div class="big">' + icon('triangle-alert', '') + '</div><h3>' + esc(err.message) + '</h3><button class="btn btn-primary" id="retry-view">Retry</button></div></div>';
      $('#retry-view').onclick = () => navigate(view, params);
    }
  }

  async function renderView(view) {
    const main = $('#main');
    switch (view) {
      case 'dashboard': return renderDashboard(main);
      case 'users': return renderUsers(main);
      case 'sessions': return renderSessions(main);
      case 'storage': return renderStorage(main);
      case 'shared': return renderShared(main);
      case 'audit': return renderAudit(main);
      case 'system': return renderSystem(main);
      case 'security': return renderSecurity(main);
      case 'settings': return renderSettings(main);
      case 'user-detail': return renderUserDetail(main, state.params.id);
    }
  }

  /* ---------------- setup ---------------- */

  async function initSetup() {
    const root = $('#setup-root');
    root.hidden = false;
    $('#admin-app').hidden = true;
    root.innerHTML =
      '<div class="setup-wrap"><div class="setup-card">' +
      '<div class="brand"><img src="/static/logo.svg" alt=""><span class="brand-name">RustDrive</span></div>' +
      '<h1>Initial Admin Setup</h1>' +
      '<p class="sub">Create the first administrator account. This step can only be done once.</p>' +
      '<form id="setup-form">' +
      '<div class="field"><label>Username</label><input id="setup-username" autocomplete="off" maxlength="32" value="jerCore"></div>' +
      '<div class="field"><label>Email</label><input id="setup-email" type="email" autocomplete="off" maxlength="255" value="magalihrhmgunawan@gmail.com"></div>' +
      '<div class="field"><label>Password</label><input id="setup-password" type="password" autocomplete="new-password" maxlength="128"></div>' +
      '<div class="field"><label>Confirm password</label><input id="setup-password2" type="password" autocomplete="new-password" maxlength="128"></div>' +
      '<div class="form-error" id="setup-error"></div>' +
      '<button class="btn btn-primary" style="width:100%" type="submit">Create Administrator</button>' +
      '</form></div></div>';
    $('#setup-form').onsubmit = async e => {
      e.preventDefault();
      const errorEl = $('#setup-error');
      errorEl.textContent = '';
      const username = $('#setup-username').value.trim();
      const email = $('#setup-email').value.trim();
      const p1 = $('#setup-password').value;
      const p2 = $('#setup-password2').value;
      if (!username || !email) { errorEl.textContent = 'Username and email are required.'; return; }
      if (p1.length < 8) { errorEl.textContent = 'Password must be at least 8 characters.'; return; }
      if (p1 !== p2) { errorEl.textContent = 'Passwords do not match.'; return; }
      try {
        await api('/api/admin/setup', { method: 'POST', json: { username, email, password: p1 } });
        toast('Administrator created. Please sign in.', 'success');
        root.hidden = true;
        $('#admin-app').hidden = false;
        await initApp();
      } catch (err) {
        errorEl.textContent = err.message;
      }
    };
  }

  /* ---------------- bootstrap ---------------- */

  async function initApp() {
    try {
      const data = await api('/api/me');
      state.me = data.user;
    } catch (_) {
      state.me = null;
    }
    if (!state.me) {
      $('#admin-app').hidden = false;
      $('#setup-root').hidden = true;
      renderLogin();
      return;
    }
    if (state.me.role !== 'super_admin' && state.me.role !== 'admin') {
      window.location.href = '/app/files';
      return;
    }
    if (state.me.must_change_password) {
      renderForcePasswordChange();
      return;
    }
    $('#admin-app').hidden = false;
    $('#setup-root').hidden = true;
    renderSidebar();
    renderTopbar();
    startHeartbeat();
    startNotificationPoll();
    navigate('dashboard');
  }

  function renderLogin() {
    const main = $('#main');
    main.innerHTML =
      '<div class="setup-wrap"><div class="setup-card">' +
      '<div class="brand"><img src="/static/logo.svg" alt=""><span class="brand-name">RustDrive Admin</span></div>' +
      '<h1>Sign in</h1><p class="sub">Administrator access only.</p>' +
      '<form id="login-form">' +
      '<div class="field"><label>Username or email</label><input id="login-id"></div>' +
      '<div class="field"><label>Password</label><input id="login-pw" type="password"></div>' +
      '<div class="form-error" id="login-error"></div>' +
      '<button class="btn btn-primary" style="width:100%" type="submit">Sign in</button>' +
      '</form></div></div>';
    $('#login-form').onsubmit = async e => {
      e.preventDefault();
      const errEl = $('#login-error');
      errEl.textContent = '';
      try {
        const data = await api('/api/auth/login', {
          method: 'POST',
          json: { identifier: $('#login-id').value.trim(), password: $('#login-pw').value },
        });
        state.me = data.user;
        if (state.me.role !== 'super_admin' && state.me.role !== 'admin') {
          window.location.href = '/app/files';
          return;
        }
        startHeartbeat();
        startNotificationPoll();
        renderSidebar();
        renderTopbar();
        navigate('dashboard');
      } catch (err) {
        errEl.textContent = err.message;
      }
    };
  }

  function renderForcePasswordChange() {
    const main = $('#main');
    main.innerHTML =
      '<div class="setup-wrap"><div class="setup-card">' +
      '<h1>Password change required</h1><p class="sub">An administrator reset your password. Set a new one to continue.</p>' +
      '<form id="force-pw-form">' +
      '<div class="field"><label>New password</label><input id="force-pw1" type="password"></div>' +
      '<div class="field"><label>Confirm new password</label><input id="force-pw2" type="password"></div>' +
      '<div class="form-error" id="force-pw-error"></div>' +
      '<button class="btn btn-primary" style="width:100%" type="submit">Update password</button>' +
      '</form></div></div>';
    $('#force-pw-form').onsubmit = async e => {
      e.preventDefault();
      const errEl = $('#force-pw-error');
      const p1 = $('#force-pw1').value;
      const p2 = $('#force-pw2').value;
      if (p1.length < 8) { errEl.textContent = 'At least 8 characters required.'; return; }
      if (p1 !== p2) { errEl.textContent = 'Passwords do not match.'; return; }
      try {
        await api('/api/me/password', { method: 'PATCH', json: { current_password: '', new_password: p1 } });
        state.me.must_change_password = false;
        toast('Password updated', 'success');
        renderSidebar(); renderTopbar(); navigate('dashboard');
      } catch (err) { errEl.textContent = err.message; }
    };
  }

  /* ---------------- heartbeat & notifications ---------------- */

  function startHeartbeat() {
    setInterval(() => {
      fetch('/api/admin/heartbeat', { method: 'POST', credentials: 'same-origin' }).catch(() => {});
    }, 60000);
  }

  function startNotificationPoll() {
    clearInterval(state.notifTimer);
    const poll = async () => {
      try {
        const data = await api('/api/admin/notifications');
        state.notifications = data.items || [];
        const dot = $('#notif-dot');
        if (dot) dot.hidden = state.notifications.length === 0;
      } catch (_) { }
    };
    poll();
    state.notifTimer = setInterval(poll, 30000);
  }

  /* ---------------- dashboard ---------------- */

  function renderChart(series, height, color, cumulative) {
    if (!series || !series.length) return '<div class="empty-state">No data</div>';
    const w = 640, h = height || 180;
    const pad = 28;
    const values = series.map(p => p.value);
    const max = Math.max(...values, 1);
    const n = series.length;
    const step = (w - pad * 2) / Math.max(n - 1, 1);
    const pts = series.map((p, i) => {
      const x = pad + i * step;
      const y = h - pad - (p.value / max) * (h - pad * 2);
      return [x, y];
    });
    const line = pts.map(([x, y], i) => (i ? 'L' : 'M') + x.toFixed(1) + ' ' + y.toFixed(1)).join(' ');
    const area = line + ' L' + (pad + (n - 1) * step).toFixed(1) + ' ' + (h - pad) + ' L' + pad + ' ' + (h - pad) + ' Z';
    const labels = series.filter((_, i) => i % Math.max(1, Math.floor(n / 6)) === 0);
    return (
      '<svg class="chart-svg" viewBox="0 0 ' + w + ' ' + h + '" preserveAspectRatio="none">' +
      '<defs><linearGradient id="g-' + color + '" x1="0" y1="0" x2="0" y2="1">' +
      '<stop offset="0%" stop-color="' + color + '" stop-opacity="0.25"/><stop offset="100%" stop-color="' + color + '" stop-opacity="0"/></linearGradient></defs>' +
      '<path d="' + area + '" fill="url(#g-' + color + ')"></path>' +
      '<path d="' + line + '" fill="none" stroke="' + color + '" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"></path>' +
      labels.map((p, i) => {
        const x = pad + i * step * Math.max(1, Math.floor(n / 6));
        return '<text x="' + x.toFixed(0) + '" y="' + (h - 8) + '" fill="#9b9ba5" font-size="11" text-anchor="middle">' +
          esc(fmtDate(p.ts)) + '</text>';
      }).join('') +
      '<text x="' + pad + '" y="18" fill="#9b9ba5" font-size="11">' + esc(fmtBytes(max)) + '</text>' +
      '</svg>'
    );
  }

  async function renderDashboard(main) {
    setCrumb('Dashboard');
    const data = await api('/api/admin/dashboard?range=' + state.chartRange);
    const s = data.stats;
    const cards = [
      ['Total Users', s.total_users, 'users'],
      ['Active Users', s.active_users, 'user-check'],
      ['Inactive Users', s.inactive_users, 'user-x'],
      ['Total Files', s.total_files, 'file-text'],
      ['Total Folders', s.total_folders, 'folder'],
      ['Storage Used', fmtBytes(s.total_storage_used), 'hard-drive'],
      ['Shared Links', s.total_shared_links, 'link'],
      ['Total Downloads', s.total_downloads, 'download'],
      ['Total Uploads', s.total_uploads, 'upload'],
    ];
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Dashboard</div><div class="page-sub">System overview</div></div>' +
      '<div class="page-actions chart-toolbar" id="range-bar">' +
      [['24h','Last 24 Hours'],['7d','Last 7 Days'],['30d','Last 30 Days'],['90d','Last 90 Days'],['all','All Time']]
        .map(([r, label]) => '<button class="btn' + (state.chartRange === r ? ' active' : '') + '" data-range="' + r + '">' + label + '</button>').join('') +
      '</div></div>' +
      '<div class="stat-grid">' + cards.map(([label, value, ic]) =>
        '<div class="stat-card"><div class="label">' + icon(ic) + esc(label) + '</div><div class="value">' + esc(value) + '</div></div>'
      ).join('') + '</div>' +
      '<div class="panel chart-card"><div class="panel-head"><span class="panel-title">User Registration</span></div><div class="chart-box">' +
      renderChart(data.series.registrations, 170, '#4f8df7') + '</div></div>' +
      '<div class="panel chart-card"><div class="panel-head"><span class="panel-title">Storage Usage</span></div><div class="chart-box">' +
      renderChart(data.series.storage_used, 170, '#9d6bff') + '</div></div>' +
      '<div class="panel chart-card"><div class="panel-head"><span class="panel-title">Upload & Download Activity</span></div>' +
      '<div class="chart-box">' + renderChart(data.series.uploads, 150, '#4ade80') + '</div>' +
      '<div class="chart-box">' + renderChart(data.series.downloads, 150, '#fbbf24') + '</div></div>' +
      '<div class="panel chart-card"><div class="panel-head"><span class="panel-title">Daily Active Users</span></div><div class="chart-box">' +
      renderChart(data.series.daily_active, 150, '#f87171') + '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Storage Distribution</span></div><div class="panel-body">' +
      (data.series.distribution.length ? data.series.distribution.map((d, i) =>
        '<div class="dist-row"><span class="dist-name">' + esc(d.username) + '</span>' +
        '<div class="dist-bar"><div class="dist-fill" style="width:' + ((d.bytes / Math.max(...data.series.distribution.map(x => x.bytes), 1)) * 100).toFixed(1) + '%"></div></div>' +
        '<span class="dist-bytes">' + fmtBytes(d.bytes) + '</span></div>'
      ).join('') : '<div class="empty-state">No storage in use</div>') + '</div></div>';
    $$('#range-bar [data-range]').forEach(b => {
      b.onclick = () => { state.chartRange = b.dataset.range; navigate('dashboard'); };
    });
  }

  /* ---------------- users ---------------- */

  async function renderUsers(main) {
    setCrumb('Management', 'Users');
    const q = new URLSearchParams();
    if (state.users.search) q.set('search', state.users.search);
    if (state.users.role) q.set('role', state.users.role);
    if (state.users.status) q.set('status', state.users.status);
    q.set('page', state.users.page);
    q.set('per_page', state.users.per_page);
    const data = await api('/api/admin/users?' + q.toString());
    state.users = { ...state.users, ...data };
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Users</div><div class="page-sub">' + data.total + ' users</div></div></div>' +
      '<div class="panel"><div class="filters" style="padding:14px 18px 0">' +
      '<input class="grow" id="u-search" placeholder="Search username or email..." value="' + esc(state.users.search || '') + '">' +
      '<select id="u-role"><option value="">All roles</option><option value="super_admin">Super Admin</option><option value="admin">Admin</option><option value="user">User</option></select>' +
      '<select id="u-status"><option value="">All statuses</option><option value="active">Active</option><option value="suspended">Suspended</option></select>' +
      '<select id="u-sort"><option value="">Sort: registered</option><option value="storage_usage">Sort: storage</option><option value="username">Sort: username</option></select>' +
      '</div><div class="table-wrap"><table class="tbl"><thead><tr>' +
      '<th>User</th><th>Role</th><th>Status</th><th>Registered</th><th>Last active</th><th class="num">Storage</th><th class="num">Files</th><th></th>' +
      '</tr></thead><tbody>' +
      (data.items || []).map(u =>
        '<tr data-uid="' + u.id + '">' +
        '<td><div class="cell-user">' + avatarMark(u.username, 26) + '<div><div class="uname">' + esc(u.username) + '</div><div class="uemail">' + esc(u.email) + '</div></div></div></td>' +
        '<td><span class="badge role ' + esc(u.role) + '">' + esc(u.role.replace('_', ' ')) + '</span></td>' +
        '<td><span class="badge ' + (u.status === 'active' ? 'active' : 'suspended') + '">' + esc(u.status) + '</span></td>' +
        '<td>' + fmtDate(u.created_at) + '</td>' +
        '<td>' + timeAgo(u.last_activity_at) + '</td>' +
        '<td class="num">' + fmtBytes(u.quota_used) + ' / ' + fmtBytes(u.quota_bytes) + '</td>' +
        '<td class="num">' + u.file_count + '</td>' +
        '<td><div class="row-actions"><button class="btn btn-sm btn-ghost" data-view-user="' + u.id + '">View</button></div></td>' +
        '</tr>'
      ).join('') +
      '</tbody></table></div>' +
      (data.total === 0 ? '<div class="empty-state">No users match the current filters.</div>' : '') +
      '<div class="pagination"><span class="info">Page ' + data.page + ' of ' + Math.max(1, Math.ceil(data.total / data.per_page)) + '</span>' +
      '<button class="btn btn-sm" data-upage="prev" ' + (data.page <= 1 ? 'disabled' : '') + '>Previous</button>' +
      '<button class="btn btn-sm" data-upage="next" ' + (data.page * data.per_page >= data.total ? 'disabled' : '') + '>Next</button>' +
      '</div></div>';

    let t;
    $('#u-search').oninput = () => { clearTimeout(t); t = setTimeout(() => { state.users.page = 1; state.users.search = $('#u-search').value.trim(); navigate('users'); }, 350); };
    $('#u-role').value = state.users.role || '';
    $('#u-status').value = state.users.status || '';
    $('#u-sort').value = state.users.sort || '';
    $('#u-role').onchange = e => { state.users.role = e.target.value; state.users.page = 1; navigate('users'); };
    $('#u-status').onchange = e => { state.users.status = e.target.value; state.users.page = 1; navigate('users'); };
    $('#u-sort').onchange = e => { state.users.sort = e.target.value; state.users.page = 1; navigate('users'); };
    $$('[data-upage]').forEach(b => {
      b.onclick = () => {
        state.users.page += b.dataset.upage === 'next' ? 1 : -1;
        navigate('users');
      };
    });
    $$('[data-view-user]').forEach(b => b.onclick = () => navigate('user-detail', { id: b.dataset.viewUser }));
  }

  async function renderUserDetail(main, id) {
    setCrumb('Management', 'Users', 'User #' + id);
    const data = await api('/api/admin/users/' + id);
    const u = data.user;
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">' + esc(u.username) + '</div>' +
      '<div class="page-sub">' + esc(u.email) + '</div></div>' +
      '<div class="page-actions">' +
      '<button class="btn btn-ghost" id="back-users">Back to users</button>' +
      '</div></div>' +
      '<div class="stat-grid">' +
      '<div class="stat-card"><div class="label">Role</div><div class="value small">' + esc(u.role.replace('_', ' ')) + '</div></div>' +
      '<div class="stat-card"><div class="label">Status</div><div class="value small">' + esc(u.status) + '</div></div>' +
      '<div class="stat-card"><div class="label">Storage</div><div class="value small">' + fmtBytes(u.quota_used) + ' / ' + fmtBytes(u.quota_bytes) + '</div></div>' +
      '<div class="stat-card"><div class="label">Files / Folders</div><div class="value small">' + u.file_count + ' / ' + u.folder_count + '</div></div>' +
      '</div>' +
      '<div class="detail-grid">' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Account Information</span></div><div class="panel-body">' +
      '<dl class="kv"><dt>Registered</dt><dd>' + fmtDate(u.created_at) + '</dd>' +
      '<dt>Last login</dt><dd>' + timeAgo(u.last_login_at) + '</dd>' +
      '<dt>Last activity</dt><dd>' + timeAgo(u.last_activity_at) + '</dd>' +
      '<dt>Force password change</dt><dd>' + (u.must_change_password ? 'Yes' : 'No') + '</dd>' +
      '<dt>2FA</dt><dd>' + (u.twofa_enabled ? 'Enabled' : 'Disabled') + '</dd></dl></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Account Actions</span></div><div class="panel-body">' +
      '<div class="filters">' +
      '<button class="btn" data-act="edit">Edit User</button>' +
      '<button class="btn" data-act="role">Change Role</button>' +
      '<button class="btn" data-act="reset">Reset Password</button>' +
      '<button class="btn btn-danger" data-act="logout">Force Logout</button>' +
      (u.status === 'active'
        ? '<button class="btn btn-danger" data-act="suspend">Suspend</button>'
        : '<button class="btn" data-act="activate">Activate</button>') +
      '<button class="btn btn-danger" data-act="quota">Set Quota</button>' +
      '<button class="btn btn-danger" data-act="delete" ' + (u.role === 'super_admin' || u.role === 'admin' ? 'disabled title="Administrators cannot be deleted"' : '') + '>Delete Account</button>' +
      '</div></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Active Sessions</span></div><div class="panel-body">' +
      (data.sessions.items.length
        ? data.sessions.items.map(s =>
            '<div class="session-card"><div class="s-ic">' + icon('smartphone') + '</div>' +
            '<div class="s-main"><div class="s-user">' + esc(s.device || 'Unknown device') + '</div>' +
            '<div class="s-meta">' + esc(s.browser || '—') + ' · ' + esc(s.ip || '—') + ' · since ' + fmtDate(s.created_at) + '</div></div>' +
            '<button class="btn btn-sm btn-danger" data-sess="' + esc(s.token_hash) + '">Revoke</button>' +
            '</div>'
          ).join('')
        : '<div class="empty-state">No active sessions</div>') +
      '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Shared Links</span></div><div class="panel-body">' +
      (data.shares.length
        ? data.shares.map(sh => '<div class="session-card"><div class="s-main"><div class="s-user">' + esc(sh.file_name) + '</div><div class="s-meta">' + sh.download_count + ' downloads · ' + fmtDate(sh.expires_at) + '</div></div></div>').join('')
        : '<div class="empty-state">No shared links</div>') +
      '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Largest Files</span></div><div class="panel-body">' +
      (data.largest_files.length
        ? '<div class="table-wrap"><table class="tbl"><tbody>' + data.largest_files.map(f =>
            '<tr><td>' + esc(f.name) + '</td><td class="num">' + fmtBytes(f.size_bytes) + '</td><td>' + fmtDate(f.created_at) + '</td></tr>'
          ).join('') + '</tbody></table></div>'
        : '<div class="empty-state">No files</div>') +
      '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Recent Activity</span></div><div class="panel-body">' +
      '<ul class="act-list">' + (data.activities || []).map(a =>
        '<li><div class="act-icon">' + icon('circle-dot') + '</div><div><div class="act-main">' + esc(a.action.replace(/_/g, ' ')) + '</div><div class="act-sub">' + esc(a.target || '') + '</div></div><div class="act-time">' + timeAgo(a.created_at) + '</div></li>'
      ).join('') + '</ul></div></div>' +
      '</div>';
    $('#back-users').onclick = () => navigate('users');
    const refresh = () => navigate('user-detail', { id });
    $$('[data-act]').forEach(b => {
      b.onclick = async () => {
        const act = b.dataset.act;
        if (act === 'edit') {
          const name = await promptModal('Edit user', 'Username', { value: u.username });
          if (name != null) {
            try { await api('/api/admin/users/' + id, { method: 'PATCH', json: { username: name } }); toast('User updated', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          }
        } else if (act === 'role') {
          const role = await promptModal('Change role', 'New role (user / admin / super_admin)', { value: u.role });
          if (role != null) {
            try { await api('/api/admin/users/' + id, { method: 'PATCH', json: { role } }); toast('Role updated', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          }
        } else if (act === 'reset') {
          const pw = await promptModal('Reset password', 'New password (minimum 8 characters)', { type: 'password' });
          if (pw != null && pw.length >= 8) {
            const force = await confirmModal('Force change at next login?', 'The user will be asked to set a new password on their next login.', 'Yes, force', false);
            try { await api('/api/admin/users/' + id + '/reset-password', { method: 'POST', json: { new_password: pw, must_change: force } }); toast('Password reset. Sessions revoked.', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          } else if (pw != null) toast('Password too short', 'error');
        } else if (act === 'logout') {
          if (await confirmModal('Force logout?', 'All sessions for this user will be revoked.', 'Revoke all', true)) {
            try { await api('/api/admin/users/' + id + '/logout', { method: 'POST' }); toast('Sessions revoked', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          }
        } else if (act === 'suspend') {
          if (await confirmModal('Suspend account?', 'The user will be logged out and blocked from signing in.', 'Suspend', true)) {
            try { await api('/api/admin/users/' + id + '/suspend', { method: 'POST' }); toast('Account suspended', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          }
        } else if (act === 'activate') {
          try { await api('/api/admin/users/' + id + '/activate', { method: 'POST' }); toast('Account activated', 'success'); refresh(); }
          catch (err) { toast(err.message, 'error'); }
        } else if (act === 'quota') {
          const q = await promptModal('Set quota', 'Quota in GB (-1 = unlimited)', { value: '5' });
          if (q != null) {
            const gb = parseFloat(q);
            if (isNaN(gb)) { toast('Invalid quota', 'error'); return; }
            try { await api('/api/admin/users/' + id + '/quota', { method: 'PUT', json: { quota_bytes: gb < 0 ? -1 : Math.round(gb * 1024 * 1024 * 1024) } }); toast('Quota updated', 'success'); refresh(); }
            catch (err) { toast(err.message, 'error'); }
          }
        } else if (act === 'delete') {
          if (await confirmModal('Delete account?', 'This permanently deletes the account. Physical files are preserved as orphaned blobs.', 'Delete', true)) {
            try { await api('/api/admin/users/' + id, { method: 'DELETE' }); toast('Account deleted', 'success'); navigate('users'); }
            catch (err) { toast(err.message, 'error'); }
          }
        }
      };
    });
    $$('[data-sess]').forEach(b => {
      b.onclick = async () => {
        if (!await confirmModal('Revoke session?', 'This session will be terminated immediately.', 'Revoke', true)) return;
        try { await api('/api/admin/sessions/' + encodeURIComponent(b.dataset.sess), { method: 'DELETE' }); toast('Session revoked', 'success'); refresh(); }
        catch (err) { toast(err.message, 'error'); }
      };
    });
  }

  /* ---------------- sessions ---------------- */

  async function renderSessions(main) {
    setCrumb('Management', 'Active Sessions');
    const data = await api('/api/admin/sessions');
    state.sessions = data;
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Active Sessions</div>' +
      '<div class="page-sub">Auto-refreshes every 10 seconds</div></div></div>' +
      '<div class="session-stats">' +
      '<div class="stat-card"><div class="label">Online</div><div class="value small" style="color:#4ade80">' + data.online + '</div></div>' +
      '<div class="stat-card"><div class="label">Idle</div><div class="value small" style="color:#fbbf24">' + data.idle + '</div></div>' +
      '<div class="stat-card"><div class="label">Offline</div><div class="value small" style="color:#9b9ba5">' + data.offline + '</div></div>' +
      '<div class="stat-card"><div class="label">Total sessions</div><div class="value small">' + data.total + '</div></div>' +
      '</div>' +
      '<div class="panel"><div class="panel-body">' +
      (data.items.length ? data.items.map(s =>
        '<div class="session-card"><div class="s-ic">' + icon('smartphone') + '</div>' +
        '<div class="s-main"><div class="s-user">' + esc(s.username) + ' <span class="badge role">' + esc(s.role) + '</span></div>' +
        '<div class="s-meta">' + esc(s.device) + ' · ' + esc(s.browser) + ' · ' + esc(s.ip || '—') + ' · since ' + fmtDate(s.created_at) + '</div>' +
        '<div class="s-meta">Last activity: ' + timeAgo(s.last_activity_at) + '</div></div>' +
        '<div><span class="presence ' + s.presence + '"><span class="pdot"></span>' + s.presence + '</span></div>' +
        '<button class="btn btn-sm btn-danger" data-sess="' + esc(s.token_hash) + '">Revoke</button>' +
        '</div>'
      ).join('') : '<div class="empty-state">No sessions</div>') +
      '</div></div>';
    $$('[data-sess]').forEach(b => {
      b.onclick = async () => {
        if (!await confirmModal('Revoke session?', 'The session will be terminated immediately.', 'Revoke', true)) return;
        try { await api('/api/admin/sessions/' + encodeURIComponent(b.dataset.sess), { method: 'DELETE' }); toast('Session revoked', 'success'); renderSessions(main); }
        catch (err) { toast(err.message, 'error'); }
      };
    });
    clearInterval(state.autoRefresh);
    state.autoRefresh = setInterval(() => renderSessions(main), 10000);
  }

  /* ---------------- storage ---------------- */

  async function renderStorage(main) {
    setCrumb('Management', 'Storage');
    const data = await api('/api/admin/storage');
    state.storage = data;
    const st = data.storage;
    const pct = st.percent;
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Storage</div><div class="page-sub">Global usage across all users</div></div></div>' +
      '<div class="stat-grid">' +
      '<div class="stat-card"><div class="label">Total capacity</div><div class="value">' + fmtBytes(st.total_bytes) + '</div></div>' +
      '<div class="stat-card"><div class="label">Used</div><div class="value">' + fmtBytes(st.used_bytes) + '</div><div class="sub">' + pct + '%</div></div>' +
      '<div class="stat-card"><div class="label">Available</div><div class="value">' + fmtBytes(st.available_bytes) + '</div></div>' +
      '<div class="stat-card"><div class="label">Files</div><div class="value">' + st.total_files + '</div></div>' +
      '<div class="stat-card"><div class="label">Folders</div><div class="value">' + st.total_folders + '</div></div>' +
      '</div>' +
      '<div class="panel" style="margin-bottom:18px"><div class="panel-head"><span class="panel-title">Usage</span></div><div class="panel-body">' +
      '<div class="meter"><div class="meter-fill' + (pct > 90 ? ' crit' : pct > 75 ? ' warn' : '') + '" style="width:' + pct + '%"></div></div></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Per-user storage</span></div>' +
      '<div class="table-wrap"><table class="tbl"><thead><tr><th>User</th><th class="num">Used</th><th class="num">Quota</th><th class="num">Files</th><th class="num">Folders</th><th></th></tr></thead><tbody>' +
      (data.users.items || []).map(u =>
        '<tr><td><div class="cell-user">' + avatarMark(u.username, 26) + '<div><div class="uname">' + esc(u.username) + '</div><div class="uemail">' + esc(u.email) + '</div></div></div></td>' +
        '<td class="num">' + fmtBytes(u.quota_used) + '</td>' +
        '<td class="num">' + fmtBytes(u.quota_bytes) + '</td>' +
        '<td class="num">' + u.file_count + '</td>' +
        '<td class="num">' + u.folder_count + '</td>' +
        '<td><button class="btn btn-sm btn-ghost" data-view-user="' + u.id + '">View</button></td></tr>'
      ).join('') + '</tbody></table></div>' +
      '<div class="pagination"><span class="info">Page ' + data.users.page + '</span>' +
      '<button class="btn btn-sm" data-upage="prev" ' + (data.users.page <= 1 ? 'disabled' : '') + '>Previous</button>' +
      '<button class="btn btn-sm" data-upage="next" ' + (data.users.page * data.users.per_page >= data.users.total ? 'disabled' : '') + '>Next</button>' +
      '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Largest files</span></div><div class="table-wrap"><table class="tbl"><tbody>' +
      (data.largest_files || []).map(f =>
        '<tr><td>' + esc(f.name) + '</td><td>' + esc(f.owner) + '</td><td class="num">' + fmtBytes(f.size_bytes) + '</td><td>' + fmtDate(f.created_at) + '</td></tr>'
      ).join('') + '</tbody></table></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Recently uploaded</span></div><div class="table-wrap"><table class="tbl"><tbody>' +
      (data.recent_files || []).map(f =>
        '<tr><td>' + esc(f.name) + '</td><td>' + esc(f.owner) + '</td><td class="num">' + fmtBytes(f.size_bytes) + '</td><td>' + fmtDate(f.created_at) + '</td></tr>'
      ).join('') + '</tbody></table></div></div>';
    $$('[data-view-user]').forEach(b => b.onclick = () => navigate('user-detail', { id: b.dataset.viewUser }));
    $$('[data-upage]').forEach(b => b.onclick = () => navigate('storage'));
  }

  /* ---------------- shared links ---------------- */

  async function renderShared(main) {
    setCrumb('Management', 'Shared Links');
    const q = new URLSearchParams();
    if (state.shares.search) q.set('search', state.shares.search);
    if (state.shares.status) q.set('status', state.shares.status);
    q.set('page', state.shares.page);
    q.set('per_page', state.shares.per_page);
    const data = await api('/api/admin/shared?' + q.toString());
    state.shares = { ...state.shares, ...data };
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Shared Links</div><div class="page-sub">' + data.total + ' links</div></div></div>' +
      '<div class="panel"><div class="filters" style="padding:14px 18px 0">' +
      '<input class="grow" id="sh-search" placeholder="Search file or owner..." value="' + esc(state.shares.search || '') + '">' +
      '<select id="sh-status"><option value="">All statuses</option><option value="active">Active</option><option value="expired">Expired</option></select>' +
      '</div><div class="table-wrap"><table class="tbl"><thead><tr>' +
      '<th>File</th><th>Owner</th><th>Created</th><th>Expires</th><th class="num">Downloads</th><th>Status</th><th>Protected</th><th></th>' +
      '</tr></thead><tbody>' +
      (data.items || []).map(sh =>
        '<tr><td>' + esc(sh.file_name) + '</td>' +
        '<td>' + esc(sh.owner) + '</td>' +
        '<td>' + fmtDate(sh.created_at) + '</td>' +
        '<td>' + fmtDate(sh.expires_at) + '</td>' +
        '<td class="num">' + sh.download_count + ' / ' + (sh.max_downloads == null ? '∞' : sh.max_downloads) + '</td>' +
        '<td><span class="badge ' + (sh.status === 'active' ? 'active' : 'expired') + '">' + esc(sh.status) + '</span></td>' +
        '<td>' + (sh.has_password ? icon('lock') : '—') + '</td>' +
        '<td><div class="row-actions">' +
        '<button class="btn btn-sm btn-ghost" data-copy-share="' + esc(sh.token) + '">Copy</button>' +
        '<button class="btn btn-sm btn-danger" data-revoke-share="' + esc(sh.token) + '">Revoke</button>' +
        '</div></td></tr>'
      ).join('') + '</tbody></table></div>' +
      (data.total === 0 ? '<div class="empty-state">No shared links match the current filters.</div>' : '') +
      '<div class="pagination"><span class="info">Page ' + data.page + ' of ' + Math.max(1, Math.ceil(data.total / data.per_page)) + '</span>' +
      '<button class="btn btn-sm" data-shpage="prev" ' + (data.page <= 1 ? 'disabled' : '') + '>Previous</button>' +
      '<button class="btn btn-sm" data-shpage="next" ' + (data.page * data.per_page >= data.total ? 'disabled' : '') + '>Next</button>' +
      '</div></div>';
    let t;
    $('#sh-search').oninput = () => { clearTimeout(t); t = setTimeout(() => { state.shares.page = 1; state.shares.search = $('#sh-search').value.trim(); navigate('shared'); }, 350); };
    $('#sh-status').value = state.shares.status || '';
    $('#sh-status').onchange = e => { state.shares.status = e.target.value; state.shares.page = 1; navigate('shared'); };
    $$('[data-shpage]').forEach(b => b.onclick = () => { state.shares.page += b.dataset.shpage === 'next' ? 1 : -1; navigate('shared'); });
    $$('[data-copy-share]').forEach(b => {
      b.onclick = async () => {
        const url = new URL('/s/' + b.dataset.copyShare, window.location.origin).href;
        try {
          if (navigator.clipboard && navigator.clipboard.writeText) {
            await navigator.clipboard.writeText(url);
          } else {
            const ta = document.createElement('textarea');
            ta.value = url; ta.style.position = 'fixed'; ta.style.opacity = '0';
            document.body.appendChild(ta); ta.select();
            document.execCommand('copy'); document.body.removeChild(ta);
          }
          toast('Link copied', 'success');
        } catch (_) { toast('Could not copy the link', 'error'); }
      };
    });
    $$('[data-revoke-share]').forEach(b => {
      b.onclick = async () => {
        if (!await confirmModal('Revoke share link?', 'This link will stop working immediately.', 'Revoke', true)) return;
        try {
          await api('/api/admin/shared/' + encodeURIComponent(b.dataset.revokeShare), { method: 'DELETE' });
          toast('Share link revoked', 'success');
          renderShared(main);
        } catch (err) { toast(err.message, 'error'); }
      };
    });
  }

  /* ---------------- audit logs ---------------- */

  async function renderAudit(main) {
    setCrumb('Monitoring', 'Audit Logs');
    const q = new URLSearchParams();
    if (state.audit.search) q.set('search', state.audit.search);
    if (state.audit.action) q.set('action', state.audit.action);
    if (state.audit.status) q.set('status', state.audit.status);
    q.set('page', state.audit.page);
    q.set('per_page', state.audit.per_page);
    const data = await api('/api/admin/audit-logs?' + q.toString());
    state.audit = { ...state.audit, ...data };
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Audit Logs</div><div class="page-sub">Append-only history of important actions</div></div>' +
      '<div class="page-actions"><button class="btn" id="export-csv">' + icon('download') + ' Export CSV</button></div></div>' +
      '<div class="panel"><div class="filters" style="padding:14px 18px 0">' +
      '<input class="grow" id="au-search" placeholder="Search actor or target..." value="' + esc(state.audit.search || '') + '">' +
      '<select id="au-action"><option value="">All actions</option>' +
      ['login','logout','login_failed','password_changed','password_reset','role_changed','account_suspended','account_activated','account_deleted','file_upload','file_download','file_delete','share_created','share_revoked','admin_action','settings_changed','session_revoked','twofa_enabled','twofa_disabled']
        .map(a => '<option value="' + a + '"' + (state.audit.action === a ? ' selected' : '') + '>' + a.replace(/_/g, ' ') + '</option>').join('') +
      '</select>' +
      '<select id="au-status"><option value="">All statuses</option><option value="success">Success</option><option value="failed">Failed</option><option value="blocked">Blocked</option></select>' +
      '</div><div class="table-wrap"><table class="tbl"><thead><tr>' +
      '<th>Time</th><th>Actor</th><th>Action</th><th>Target</th><th>Status</th><th>IP</th>' +
      '</tr></thead><tbody>' +
      (data.items || []).map(a =>
        '<tr><td class="mono">' + timeAgo(a.created_at) + '</td>' +
        '<td>' + esc(a.actor || 'system') + '</td>' +
        '<td>' + esc(a.action.replace(/_/g, ' ')) + '</td>' +
        '<td>' + esc(a.target || '—') + '</td>' +
        '<td><span class="badge ' + (a.status === 'success' ? 'active' : a.status === 'failed' ? 'warning' : 'suspended') + '">' + esc(a.status) + '</span></td>' +
        '<td class="mono">' + esc(a.ip || '—') + '</td></tr>'
      ).join('') + '</tbody></table></div>' +
      (data.total === 0 ? '<div class="empty-state">No logs match the current filters.</div>' : '') +
      '<div class="pagination"><span class="info">Page ' + data.page + ' of ' + Math.max(1, Math.ceil(data.total / data.per_page)) + ' · ' + data.total + ' rows</span>' +
      '<button class="btn btn-sm" data-aupage="prev" ' + (data.page <= 1 ? 'disabled' : '') + '>Previous</button>' +
      '<button class="btn btn-sm" data-aupage="next" ' + (data.page * data.per_page >= data.total ? 'disabled' : '') + '>Next</button>' +
      '</div></div>';
    let t;
    $('#au-search').oninput = () => { clearTimeout(t); t = setTimeout(() => { state.audit.page = 1; state.audit.search = $('#au-search').value.trim(); navigate('audit'); }, 350); };
    $('#au-action').value = state.audit.action || '';
    $('#au-status').value = state.audit.status || '';
    $('#au-action').onchange = e => { state.audit.action = e.target.value; state.audit.page = 1; navigate('audit'); };
    $('#au-status').onchange = e => { state.audit.status = e.target.value; state.audit.page = 1; navigate('audit'); };
    $$('[data-aupage]').forEach(b => b.onclick = () => { state.audit.page += b.dataset.aupage === 'next' ? 1 : -1; navigate('audit'); });
    $('#export-csv').onclick = () => {
      const params = new URLSearchParams();
      if (state.audit.search) params.set('search', state.audit.search);
      if (state.audit.action) params.set('action', state.audit.action);
      if (state.audit.status) params.set('status', state.audit.status);
      window.location.href = '/api/admin/audit-logs/export.csv?' + params.toString();
    };
  }

  /* ---------------- system health ---------------- */

  async function renderSystem(main) {
    setCrumb('Monitoring', 'System Health');
    const health = await api('/api/admin/system');
    const metrics = await api('/api/admin/system/metrics');
    state.health = health;
    const m = health.memory, d = health.disk;
    const statusCls = health.status;
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">System Health</div><div class="page-sub">Live metrics from the server</div></div>' +
      '<div class="page-actions"><span class="status-pill ' + statusCls + '"><span class="pdot"></span>' + esc(statusCls) + '</span></div></div>' +
      '<div class="health-grid">' +
      '<div class="health-card"><div class="hc-label">CPU Usage</div><div class="hc-value">' + health.cpu_percent + '%</div><div class="meter"><div class="meter-fill ' + (health.cpu_percent > 90 ? 'crit' : health.cpu_percent > 75 ? 'warn' : '') + '" style="width:' + health.cpu_percent + '%"></div></div></div>' +
      '<div class="health-card"><div class="hc-label">Memory</div><div class="hc-value">' + m.used_mb + ' MB</div><div class="hc-sub">of ' + m.total_mb + ' MB (' + m.percent + '%)</div><div class="meter"><div class="meter-fill ' + (m.percent > 90 ? 'crit' : m.percent > 75 ? 'warn' : '') + '" style="width:' + m.percent + '%"></div></div></div>' +
      '<div class="health-card"><div class="hc-label">Disk</div><div class="hc-value">' + d.used_mb + ' MB</div><div class="hc-sub">of ' + d.total_mb + ' MB (' + d.percent + '%)</div><div class="meter"><div class="meter-fill ' + (d.percent > 90 ? 'crit' : d.percent > 75 ? 'warn' : '') + '" style="width:' + d.percent + '%"></div></div></div>' +
      '<div class="health-card"><div class="hc-label">Network</div><div class="hc-value small">' + health.network.rx_kbps + ' KB/s ↓</div><div class="hc-sub">' + health.network.tx_kbps + ' KB/s ↑</div></div>' +
      '<div class="health-card"><div class="hc-label">Uptime</div><div class="hc-value small">' + Math.floor(health.uptime_secs / 86400) + 'd ' + Math.floor((health.uptime_secs % 86400) / 3600) + 'h</div></div>' +
      '<div class="health-card"><div class="hc-label">Database</div><div class="hc-value small">' + (health.database.status === 'ok' ? 'OK' : 'Error') + '</div><div class="hc-sub">' + health.database.connections + ' connections</div></div>' +
      '<div class="health-card"><div class="hc-label">Storage health</div><div class="hc-value small">' + esc(health.storage_health) + '</div></div>' +
      '</div>' +
      '<div class="panel chart-card"><div class="panel-head"><span class="panel-title">CPU / Memory / Disk (24h)</span></div>' +
      '<div class="chart-box">' + renderChart((metrics.samples || []).map(s => ({ ts: s.ts, value: s.cpu })), 160, '#4f8df7') + '</div>' +
      '<div class="chart-box">' + renderChart((metrics.samples || []).map(s => ({ ts: s.ts, value: s.mem_percent })), 160, '#fbbf24') + '</div>' +
      '<div class="chart-box">' + renderChart((metrics.samples || []).map(s => ({ ts: s.ts, value: s.disk_percent })), 160, '#f87171') + '</div>' +
      '</div>';
    clearInterval(state.autoRefresh);
    state.autoRefresh = setInterval(() => renderSystem(main), 15000);
  }

  /* ---------------- security ---------------- */

  async function renderSecurity(main) {
    setCrumb('Monitoring', 'Security Center');
    const data = await api('/api/admin/security');
    state.security = data;
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Security Center</div><div class="page-sub">Failed logins, suspicious sessions and policies</div></div>' +
      '<div class="page-actions"><button class="btn btn-danger" id="revoke-suspicious">Revoke suspicious sessions</button></div></div>' +
      '<div class="stat-grid">' +
      '<div class="stat-card"><div class="label">Failed logins (24h)</div><div class="value">' + data.failed_total + '</div></div>' +
      '<div class="stat-card"><div class="label">Locked accounts (15m)</div><div class="value">' + data.lockouts.length + '</div></div>' +
      '<div class="stat-card"><div class="label">Suspicious sessions</div><div class="value">' + data.suspicious_sessions.length + '</div></div>' +
      '</div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Policies</span></div><div class="panel-body">' +
      '<dl class="kv">' +
      '<dt>Max login attempts</dt><dd>' + data.policies.max_login_attempts + ' / 15 min</dd>' +
      '<dt>Password minimum length</dt><dd>' + data.policies.password_min_length + '</dd>' +
      '<dt>2FA policy</dt><dd>' + esc(data.policies.twofa_policy) + '</dd>' +
      '</dl></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Suspicious sessions</span></div><div class="panel-body">' +
      (data.suspicious_sessions.length
        ? data.suspicious_sessions.map(s =>
            '<div class="session-card"><div class="s-ic">' + icon('shield-alert') + '</div>' +
            '<div class="s-main"><div class="s-user">' + esc(s.username) + '</div>' +
            '<div class="s-meta">' + esc(s.ip || '—') + ' · ' + esc(s.device || '?') + ' · last active ' + timeAgo(s.last_activity_at) + '</div></div>' +
            '</div>'
          ).join('')
        : '<div class="empty-state">No suspicious sessions detected</div>') +
      '</div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Recent failed logins</span></div>' +
      '<div class="table-wrap"><table class="tbl"><thead><tr><th>Actor</th><th>Time</th><th>IP</th></tr></thead><tbody>' +
      (data.failed_recent || []).map(([actor, ts, ip]) =>
        '<tr><td>' + esc(actor) + '</td><td>' + timeAgo(ts) + '</td><td class="mono">' + esc(ip) + '</td></tr>'
      ).join('') + '</tbody></table></div></div>';
    $('#revoke-suspicious').onclick = async () => {
      if (!await confirmModal('Revoke all suspicious sessions?', 'All sessions flagged as suspicious will be terminated.', 'Revoke all', true)) return;
      try {
        const res = await api('/api/admin/security/revoke-suspicious', { method: 'POST' });
        toast(res.revoked + ' sessions revoked', 'success');
        renderSecurity(main);
      } catch (err) { toast(err.message, 'error'); }
    };
  }

  /* ---------------- settings ---------------- */

  async function renderSettings(main) {
    setCrumb('Configuration', 'Settings');
    const data = await api('/api/admin/settings');
    state.settings = data.settings;
    const S = k => state.settings[k] != null ? state.settings[k] : '';
    main.innerHTML =
      '<div class="page-head"><div><div class="page-title">Application Settings</div><div class="page-sub">Changes apply immediately</div></div>' +
      '<div class="page-actions"><button class="btn btn-primary" id="save-settings">Save changes</button></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">General</span></div><div class="panel-body">' +
      '<div class="filters">' +
      '<div style="flex:1;min-width:220px"><label>Application name</label><input id="set-app_name" value="' + esc(S('app_name')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Registration enabled</label><select id="set-registration_enabled"><option value="1" ' + (S('registration_enabled') === '1' ? 'selected' : '') + '>Yes</option><option value="0" ' + (S('registration_enabled') !== '1' ? 'selected' : '') + '>No</option></select></div>' +
      '<div style="flex:1;min-width:220px"><label>Maintenance mode</label><select id="set-maintenance_mode"><option value="0" ' + (S('maintenance_mode') !== '1' ? 'selected' : '') + '>Off</option><option value="1" ' + (S('maintenance_mode') === '1' ? 'selected' : '') + '>On</option></select></div>' +
      '</div></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Storage</span></div><div class="panel-body">' +
      '<div class="filters">' +
      '<div style="flex:1;min-width:220px"><label>Max upload size (MB)</label><input id="set-max_upload_mb" type="number" min="1" value="' + esc(S('max_upload_mb')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Default quota (bytes)</label><input id="set-default_quota_bytes" type="number" min="0" value="' + esc(S('default_quota_bytes')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Max storage quota (bytes)</label><input id="set-max_storage_quota_bytes" type="number" min="0" value="' + esc(S('max_storage_quota_bytes')) + '"></div>' +
      '<div style="flex:1;min-width:260px"><label>Allowed extensions (comma separated, empty = all)</label><input id="set-allowed_extensions" value="' + esc(S('allowed_extensions')) + '"></div>' +
      '</div></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">Security</span></div><div class="panel-body">' +
      '<div class="filters">' +
      '<div style="flex:1;min-width:220px"><label>Session expiration (hours)</label><input id="set-session_ttl_hours" type="number" min="1" value="' + esc(S('session_ttl_hours')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Max login attempts</label><input id="set-max_login_attempts" type="number" min="1" value="' + esc(S('max_login_attempts')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Password minimum length</label><input id="set-password_min_length" type="number" min="6" value="' + esc(S('password_min_length')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>2FA policy</label><select id="set-twofa_policy"><option value="optional" ' + (S('twofa_policy') === 'optional' ? 'selected' : '') + '>Optional</option><option value="required" ' + (S('twofa_policy') === 'required' ? 'selected' : '') + '>Required</option><option value="disabled" ' + (S('twofa_policy') === 'disabled' ? 'selected' : '') + '>Disabled</option></select></div>' +
      '</div></div></div>' +
      '<div class="panel"><div class="panel-head"><span class="panel-title">System</span></div><div class="panel-body">' +
      '<div class="filters">' +
      '<div style="flex:1;min-width:220px"><label>Default user role</label><select id="set-default_user_role"><option value="user" ' + (S('default_user_role') === 'user' ? 'selected' : '') + '>User</option><option value="admin" ' + (S('default_user_role') === 'admin' ? 'selected' : '') + '>Admin</option></select></div>' +
      '<div style="flex:1;min-width:220px"><label>Public sharing enabled</label><select id="set-public_sharing_enabled"><option value="1" ' + (S('public_sharing_enabled') === '1' ? 'selected' : '') + '>Yes</option><option value="0" ' + (S('public_sharing_enabled') !== '1' ? 'selected' : '') + '>No</option></select></div>' +
      '<div style="flex:1;min-width:220px"><label>Max share expiration (days)</label><input id="set-max_share_expiration_days" type="number" min="1" value="' + esc(S('max_share_expiration_days')) + '"></div>' +
      '<div style="flex:1;min-width:220px"><label>Timezone</label><input id="set-timezone" value="' + esc(S('timezone')) + '"></div>' +
      '</div></div></div>';
    $('#save-settings').onclick = async () => {
      const settings = {};
      settings.app_name = $('#set-app_name').value.trim();
      settings.registration_enabled = $('#set-registration_enabled').value;
      settings.maintenance_mode = $('#set-maintenance_mode').value;
      settings.max_upload_mb = $('#set-max_upload_mb').value;
      settings.default_quota_bytes = $('#set-default_quota_bytes').value;
      settings.max_storage_quota_bytes = $('#set-max_storage_quota_bytes').value;
      settings.allowed_extensions = $('#set-allowed_extensions').value.trim();
      settings.session_ttl_hours = $('#set-session_ttl_hours').value;
      settings.max_login_attempts = $('#set-max_login_attempts').value;
      settings.password_min_length = $('#set-password_min_length').value;
      settings.twofa_policy = $('#set-twofa_policy').value;
      settings.default_user_role = $('#set-default_user_role').value;
      settings.public_sharing_enabled = $('#set-public_sharing_enabled').value;
      settings.max_share_expiration_days = $('#set-max_share_expiration_days').value;
      settings.timezone = $('#set-timezone').value.trim();
      try {
        await api('/api/admin/settings', { method: 'PUT', json: { settings } });
        toast('Settings saved', 'success');
      } catch (err) { toast(err.message, 'error'); }
    };
  }

  /* ---------------- topbar events ---------------- */

  function bindTopbar() {
    $('#notif-btn').onclick = e => {
      e.stopPropagation();
      const panel = $('#notif-panel');
      panel.hidden = !panel.hidden;
      if (!panel.hidden) {
        panel.innerHTML = state.notifications.length
          ? state.notifications.map(n =>
              '<div class="notif-item"><div class="n-icon' + (n.status === 'failed' || n.status === 'blocked' ? ' danger' : '') + '">' + icon('bell') + '</div>' +
              '<div><div class="n-title">' + esc(n.action.replace(/_/g, ' ')) + '</div>' +
              '<div class="n-side">by ' + esc(n.actor) + ' · ' + esc(n.target || '') + '</div></div>' +
              '<div class="n-time">' + timeAgo(n.created_at) + '</div></div>'
            ).join('')
          : '<div class="notif-empty">No recent notifications</div>';
      }
    };
    $('#profile-btn').onclick = e => {
      e.stopPropagation();
      const menu = $('#profile-menu');
      menu.hidden = !menu.hidden;
    };
    $('#logout-btn').onclick = async () => {
      try { await api('/api/auth/logout', { method: 'POST' }); } catch (_) { }
      window.location.href = '/app/files';
    };
    $('#back-to-app').onclick = () => { window.location.href = '/app/files'; };
    document.addEventListener('click', e => {
      if (!e.target.closest('.notif-wrap')) $('#notif-panel').hidden = true;
      if (!e.target.closest('.profile-wrap')) $('#profile-menu').hidden = true;
    });
  }

  /* ---------------- init ---------------- */

  async function init() {
    bindTopbar();
    try {
      const setup = await api('/api/admin/setup/status');
      if (setup.setup_required) {
        await initSetup();
        return;
      }
    } catch (_) { }
    await initApp();
  }

  init();
})();
