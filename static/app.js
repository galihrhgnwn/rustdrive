(() => {
  'use strict';

  /* Interface strings for English and Indonesian. */
  const I18N = {
    en: {
      appName: 'RustDrive', signIn: 'Sign in', signUp: 'Create account',
      identifier: 'Username or email', username: 'Username', email: 'Email', password: 'Password',
      noAccount: "Don't have an account?", hasAccount: 'Already have an account?',
      authSubIn: 'Welcome back, sign in to access your files.',
      authSubUp: 'Create an account to start storing files.',
      logout: 'Log out', upload: 'Upload file', newFolder: 'New folder',
      myFiles: 'My Files', shares: 'Shared links', searchPlaceholder: 'Search files...',
      home: 'Home', listView: 'List', gridView: 'Grid',
      name: 'Name', size: 'Size', modified: 'Modified', actions: '',
      empty: 'This folder is empty.', emptyHint: 'Upload a file or create a folder to get started.',
      searchEmpty: 'No files match your search.',
      download: 'Download', rename: 'Rename', move: 'Move to...', copy: 'Copy', delete: 'Delete', share: 'Share link',
      revoke: 'Revoke', noShares: 'No share links yet.', noSharesHint: 'Open a file menu and select “Share link”.',
      createShare: 'Create share link', maxDownloads: 'Max downloads (optional)',
      expireDays: 'Expires in (days)', sharePassword: 'Password (optional)', allowDownload: 'Allow download', createLink: 'Create link', close: 'Close', cancel: 'Cancel', confirm: 'Confirm',
      copyLink: 'Copy', copied: 'Copied!', linkCreated: 'Share link created',
      copyFailed: 'Could not copy the link. Please try again.', revoked: 'Share link revoked', retry: 'Retry', revokeTitle: 'Revoke link',
      renameTitle: 'Rename', newName: 'New name', moveTitle: 'Move to folder', rootFolder: 'Root',
      deleteTitle: 'Delete', deleteConfirm: 'Move this item to trash?',
      deleteWarn: 'You can restore it from Trash later.',
      revokeConfirm: 'Revoke this share link? It will stop working immediately.',
      quotaLabel: 'Storage used', of: 'of', free: 'free',
      errors: { generic: 'Something went wrong. Please try again.',
        unauthorized: 'Your session has expired. Please sign in again.',
        invalidInput: 'Please fill in all fields correctly.',
        notFound: 'The item was not found.' },
      createFolder: 'Folder name', folderCreated: 'Folder created', fileUploaded: 'Uploaded',
      createFile: 'Create file', fileName: 'File name', fileCreated: 'File created', open: 'Open', newMenu: 'New',
      renamed: 'Renamed', moved: 'Moved', deleted: 'Deleted', copied: 'Copied',
      confirmText: 'Confirm', cancelText: 'Cancel',
      theme: 'Theme', lang: 'Language',
      editProfile: 'Edit profile', accountSettings: 'Account settings',
      profileTitle: 'Profile', photoLabel: 'Photo', changePhoto: 'Change photo',
      profileUpdated: 'Profile updated', avatarUpdated: 'Profile picture updated',
      usernameInfo: 'Username', emailInfo: 'Email', memberSince: 'Member since',
      settingsTitle: 'Account settings', passwordSection: 'Change password',
      currentPassword: 'Current password', newPassword: 'New password', confirmPassword: 'Confirm new password',
      passwordHint: 'At least 8 characters.', passwordMismatch: 'New passwords do not match.',
      passwordChanged: 'Password changed successfully', usernameSection: 'Change username',
      emailSection: 'Change email', saveChanges: 'Save changes', saved: 'Saved',
      usernameUpdated: 'Username updated', emailUpdated: 'Email updated',
      showPassword: 'Show password', hidePassword: 'Hide password',
      forgotPassword: 'Forgot password?', forgotTitle: 'Reset password',
      forgotSub: 'Enter your email address and we will send you a reset link.',
      forgotEmailPlaceholder: 'you@example.com', sendResetLink: 'Send reset link',
      otpCode: 'Verification code', otpSent: 'Enter the 6-digit code we emailed you.', verifyCode: 'Verify code', backText: 'Back',
      recoveryNotImplemented: 'This build displays the reset token inline instead of sending email.',
      resetPasswordTitle: 'Set a new password', resetPasswordSub: 'Enter a new password for your account.',
      cropTitle: 'Crop photo', cropHint: 'Drag to move, scroll or pinch to zoom.',
      zoomIn: 'Zoom in', zoomOut: 'Zoom out', cropCancel: 'Cancel', cropDone: 'Done',
      badImage: 'That file could not be read as an image.',
      unsupportedType: 'Please choose a JPG, PNG, or WebP image.',
      editorTitle: 'Code editor', saved: 'Saved', unsaved: 'Unsaved changes', saving: 'Saving…',
      saveFailed: 'Save failed', save: 'Save', find: 'Find', wordWrap: 'Word wrap',
      zoomFont: 'Font size', close: 'Close', download: 'Download',
      undo: 'Undo', redo: 'Redo', type: 'Type', unknown: 'Unknown',
      editorTooLarge: 'This file is too large to open in the editor (max 2 MB).',
      binaryFile: 'Binary files cannot be opened in the editor.',
      fileChanged: 'This file was changed on disk since you opened it.',
      reloadFile: 'Reload', overwriteFile: 'Overwrite',
      closeUnsaved: 'You have unsaved changes in this file.',
      discard: 'Discard', keepEditing: 'Keep editing',
      noFolder: 'This folder is empty.',
      uploadFailed: 'Upload failed',
      recent: 'Recent', favorites: 'Favorites', trash: 'Trash', storage: 'Storage',
      toggleView: 'Switch view', uploads: 'Uploads', info: 'Info', versions: 'Version history',
      restore: 'Restore', purge: 'Delete forever', emptyTrash: 'Empty trash',
      trashEmpty: 'Trash is empty.', recentEmpty: 'No recent files yet.', favEmpty: 'No favorites yet.',
      fav: 'Add to favorites', unfav: 'Remove from favorites',
      location: 'Location', owner: 'Owner', created: 'Created', folderType: 'Folder', deleted: 'Deleted',
      diffTitle: 'Compare versions', restoreConfirm: 'Restore this version? The current file will be preserved as a new version.',
      restored: 'Version restored', purgeConfirm: 'Permanently delete this item? This cannot be undone.',
      purged: 'Deleted permanently', emptyTrashConfirm: 'Permanently delete everything in trash?',
      collapseSidebar: 'Collapse sidebar', typeAll: 'All types', contentSearch: 'Search inside file contents',
      clearFilters: 'Reset filters', sortName: 'Name', sortSize: 'Size', orderDesc: 'Modified',
      minSize: 'Min size', maxSize: 'Max size',
      catCode: 'Code', catImages: 'Images', catVideos: 'Videos', catAudio: 'Audio',
      catDocs: 'Documents', catArchives: 'Archives', catOther: 'Other',
      filesCount: 'files', foldersCount: 'folders', uploadPanel: 'Uploads',
      cancel: 'Cancel', retry: 'Retry', uploading: 'Uploading', done: 'Done', failed: 'Failed',
      compare: 'Compare', current: 'Current version', noVersions: 'No saved versions yet. Save the file to create version history.',
    },
    id: {
      appName: 'RustDrive', signIn: 'Masuk', signUp: 'Buat akun',
      identifier: 'Nama pengguna atau email', username: 'Nama pengguna', email: 'Email', password: 'Kata sandi',
      noAccount: 'Belum punya akun?', hasAccount: 'Sudah punya akun?',
      authSubIn: 'Selamat datang kembali, masuk untuk mengakses file Anda.',
      authSubUp: 'Buat akun untuk mulai menyimpan file.',
      logout: 'Keluar', upload: 'Unggah file', newFolder: 'Folder baru',
      myFiles: 'File Saya', shares: 'Tautan dibagikan', searchPlaceholder: 'Cari file...',
      home: 'Beranda', listView: 'Daftar', gridView: 'Grid',
      name: 'Nama', size: 'Ukuran', modified: 'Diubah', actions: '',
      empty: 'Folder ini kosong.', emptyHint: 'Unggah file atau buat folder untuk memulai.',
      searchEmpty: 'Tidak ada file yang cocok dengan pencarian Anda.',
      download: 'Unduh', rename: 'Ubah nama', move: 'Pindahkan ke...', copy: 'Salin', delete: 'Hapus', share: 'Bagikan tautan',
      revoke: 'Cabut', noShares: 'Belum ada tautan dibagikan.', noSharesHint: 'Buka menu file dan pilih “Bagikan tautan”.',
      createShare: 'Buat tautan berbagi', maxDownloads: 'Maks. unduhan (opsional)',
      expireDays: 'Kadaluarsa (hari)', sharePassword: 'Kata sandi (opsional)', allowDownload: 'Izinkan unduhan', createLink: 'Buat tautan', close: 'Tutup', cancel: 'Batal', confirm: 'Konfirmasi',
      copyLink: 'Salin', copied: 'Tersalin!', linkCreated: 'Tautan berbagi dibuat',
      copyFailed: 'Tidak dapat menyalin tautan. Coba lagi.', revoked: 'Tautan dicabut', retry: 'Coba lagi', revokeTitle: 'Cabut tautan',
      renameTitle: 'Ubah nama', newName: 'Nama baru', moveTitle: 'Pindahkan ke folder', rootFolder: 'Root',
      deleteTitle: 'Hapus', deleteConfirm: 'Pindahkan item ini ke sampah?',
      deleteWarn: 'Anda dapat memulihkannya dari Sampah nanti.',
      revokeConfirm: 'Cabut tautan berbagi ini? Tautan akan langsung berhenti bekerja.',
      quotaLabel: 'Penyimpanan terpakai', of: 'dari', free: 'tersisa',
      errors: { generic: 'Terjadi kesalahan. Silakan coba lagi.',
        unauthorized: 'Sesi Anda berakhir. Silakan masuk kembali.',
        invalidInput: 'Mohon isi semua kolom dengan benar.',
        notFound: 'Item tidak ditemukan.' },
      createFolder: 'Nama folder', folderCreated: 'Folder dibuat', fileUploaded: 'Terunggah',
      createFile: 'Buat file', fileName: 'Nama file', fileCreated: 'File dibuat', open: 'Buka', newMenu: 'Baru',
      renamed: 'Nama diubah', moved: 'Dipindahkan', deleted: 'Dihapus', copied: 'Disalin',
      confirmText: 'Konfirmasi', cancelText: 'Batal',
      theme: 'Tema', lang: 'Bahasa',
      editProfile: 'Ubah profil', accountSettings: 'Pengaturan akun',
      profileTitle: 'Profil', photoLabel: 'Foto', changePhoto: 'Ubah foto',
      profileUpdated: 'Profil diperbarui', avatarUpdated: 'Foto profil diperbarui',
      usernameInfo: 'Nama pengguna', emailInfo: 'Email', memberSince: 'Anggota sejak',
      settingsTitle: 'Pengaturan akun', passwordSection: 'Ubah kata sandi',
      currentPassword: 'Kata sandi saat ini', newPassword: 'Kata sandi baru', confirmPassword: 'Ulangi kata sandi baru',
      passwordHint: 'Minimal 8 karakter.', passwordMismatch: 'Kata sandi baru tidak cocok.',
      passwordChanged: 'Kata sandi berhasil diubah', usernameSection: 'Ubah nama pengguna',
      emailSection: 'Ubah email', saveChanges: 'Simpan perubahan', saved: 'Tersimpan',
      usernameUpdated: 'Nama pengguna diperbarui', emailUpdated: 'Email diperbarui',
      showPassword: 'Tampilkan kata sandi', hidePassword: 'Sembunyikan kata sandi',
      forgotPassword: 'Lupa kata sandi?', forgotTitle: 'Atur ulang kata sandi',
      forgotSub: 'Masukkan alamat email Anda dan kami akan mengirimkan tautan atur ulang.',
      forgotEmailPlaceholder: 'anda@contoh.com', sendResetLink: 'Kirim tautan atur ulang',
      otpCode: 'Kode verifikasi', otpSent: 'Masukkan kode 6 digit yang kami kirim ke email Anda.', verifyCode: 'Verifikasi kode', backText: 'Kembali',
      recoveryNotImplemented: 'Build ini menampilkan token atur ulang langsung di layar, bukan mengirim email.',
      resetPasswordTitle: 'Buat kata sandi baru', resetPasswordSub: 'Masukkan kata sandi baru untuk akun Anda.',
      cropTitle: 'Potong foto', cropHint: 'Geser untuk memindahkan, gulir atau cubit untuk memperbesar.',
      zoomIn: 'Perbesar', zoomOut: 'Perkecil', cropCancel: 'Batal', cropDone: 'Selesai',
      badImage: 'File tidak dapat dibaca sebagai gambar.',
      unsupportedType: 'Pilih gambar JPG, PNG, atau WebP.',
      editorTitle: 'Editor kode', saved: 'Tersimpan', unsaved: 'Perubahan belum disimpan', saving: 'Menyimpan…',
      saveFailed: 'Gagal menyimpan', save: 'Simpan', find: 'Cari', wordWrap: 'Bungkus kata',
      zoomFont: 'Ukuran huruf', close: 'Tutup', download: 'Unduh',
      undo: 'Urungkan', redo: 'Ulangi', type: 'Jenis', unknown: 'Tidak dikenal',
      editorTooLarge: 'File terlalu besar untuk dibuka di editor (maks 2 MB).',
      binaryFile: 'File biner tidak dapat dibuka di editor.',
      fileChanged: 'File ini berubah di penyimpanan sejak dibuka.',
      reloadFile: 'Muat ulang', overwriteFile: 'Timpa',
      closeUnsaved: 'Ada perubahan yang belum disimpan di file ini.',
      discard: 'Buang', keepEditing: 'Tetap edit',
      noFolder: 'Folder ini kosong.',
      uploadFailed: 'Unggah gagal',
      recent: 'Terbaru', favorites: 'Favorit', trash: 'Sampah', storage: 'Penyimpanan',
      toggleView: 'Ganti tampilan', uploads: 'Unggahan', info: 'Info', versions: 'Riwayat versi',
      restore: 'Pulihkan', purge: 'Hapus permanen', emptyTrash: 'Kosongkan sampah',
      trashEmpty: 'Sampah kosong.', recentEmpty: 'Belum ada file terbaru.', favEmpty: 'Belum ada favorit.',
      fav: 'Tambah ke favorit', unfav: 'Hapus dari favorit',
      location: 'Lokasi', owner: 'Pemilik', created: 'Dibuat', folderType: 'Folder', deleted: 'Dihapus',
      diffTitle: 'Bandingkan versi', restoreConfirm: 'Pulihkan versi ini? File saat ini akan disimpan sebagai versi baru.',
      restored: 'Versi dipulihkan', purgeConfirm: 'Hapus item ini secara permanen? Tidak dapat dibatalkan.',
      purged: 'Dihapus permanen', emptyTrashConfirm: 'Hapus permanen semua isi sampah?',
      collapseSidebar: 'Ciutkan sidebar', typeAll: 'Semua tipe', contentSearch: 'Cari isi file',
      clearFilters: 'Atur ulang filter', sortName: 'Nama', sortSize: 'Ukuran', orderDesc: 'Diubah',
      minSize: 'Ukuran min', maxSize: 'Ukuran maks',
      catCode: 'Kode', catImages: 'Gambar', catVideos: 'Video', catAudio: 'Audio',
      catDocs: 'Dokumen', catArchives: 'Arsip', catOther: 'Lainnya',
      filesCount: 'file', foldersCount: 'folder', uploadPanel: 'Unggahan',
      cancel: 'Batal', retry: 'Ulangi', uploading: 'Mengunggah', done: 'Selesai', failed: 'Gagal',
      compare: 'Bandingkan', current: 'Versi saat ini', noVersions: 'Belum ada versi tersimpan. Simpan file untuk membuat riwayat versi.',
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
    sharesLoading: false,
    sharesError: null,
    view: 'files',     // files | shares
    search: null,      // active search term or null
    quota: { used: 0, total: 0 },
    avatarBust: 0,
    grid: localStorage.getItem('rd_view') === 'grid',
    sel: null,          // node id selected for the info panel
    storage: null,
    filters: { type: '', ext: '', min: '', max: '', sort: 'updated', order: 'desc', content: false }
  };

  const $ = sel => document.querySelector(sel);
  const app = $('#app');

  function t(key) { return (I18N[lang] || I18N.en)[key] ?? I18N.en[key] ?? key; }
  function errMsg(key) { return ((I18N[lang] || I18N.en).errors || {})[key] ?? I18N.en.errors[key] ?? t('errors.generic'); }

  function esc(s) {
    return String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  }

  /* Inline Lucide icon path data. */
  const ICON_PATHS = {
    folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    folderOpen: '<path d="m6 14 1.45-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.55 6a2 2 0 0 1-1.94 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.93a2 2 0 0 1 1.66.9l.82 1.2a2 2 0 0 0 1.66.9H18a2 2 0 0 1 2 2v2"/>',
    file: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>',
    fileText: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>',
    image: '<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>',
    video: '<path d="m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5"/><rect width="18" height="18" x="3" y="3" rx="2"/>',
    music: '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>',
    archive: '<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>',
    table: '<path d="M12 3v18"/><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/>',
    presentation: '<path d="M2 3h20"/><path d="M21 3v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V3"/><path d="m7 21 5-5 5 5"/>',
    search: '<circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>',
    upload: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/>',
    pencil: '<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/>',
    copy: '<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>',
    link: '<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>',
    trash: '<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/>',
    plus: '<path d="M5 12h14"/><path d="M12 5v14"/>',
    moon: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>',
    monitor: '<rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/>',
    more: '<circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/>',
    settings: '<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
    logout: '<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" x2="9" y1="12" y2="12"/>',
    user: '<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>',
    mail: '<rect width="20" height="16" x="2" y="4" rx="2"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/>',
    eye: '<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>',
    eyeOff: '<path d="M9.88 9.88a3 3 0 1 0 4.24 4.24"/><path d="M10.73 5.08A10.43 10.43 0 0 1 12 5c7 0 10 7 10 7a13.16 13.16 0 0 1-1.67 2.68"/><path d="M6.61 6.61A13.526 13.526 0 0 0 2 12s3 7 10 7a9.74 9.74 0 0 0 5.39-1.61"/><line x1="2" x2="22" y1="2" y2="22"/>',
    key: '<path d="m21 2-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0 3 3L22 7l-3-3m-3.5 3.5L19 4"/>',
    zoomIn: '<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="11" x2="11" y1="8" y2="14"/><line x1="8" x2="14" y1="11" y2="11"/>',
    zoomOut: '<circle cx="11" cy="11" r="8"/><line x1="21" x2="16.65" y1="21" y2="16.65"/><line x1="8" x2="14" y1="11" y2="11"/>',
    undo: '<path d="M3 7v6h6"/><path d="M21 17a9 9 0 0 0-15-6.7L3 13"/>',
    redo: '<path d="M21 7v6h-6"/><path d="M3 17a9 9 0 0 1 15-6.7L21 13"/>',
    x: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
    save: '<path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/>',
    wrapText: '<line x1="3" x2="21" y1="6" y2="6"/><path d="M3 12h15a3 3 0 1 1 0 6h-4"/><polyline points="16 16 14 18 16 20"/><line x1="3" x2="10" y1="18" y2="18"/>',
    info: '<circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/>',
    star: '<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>',
    grid: '<rect width="7" height="7" x="3" y="3" rx="1"/><rect width="7" height="7" x="14" y="3" rx="1"/><rect width="7" height="7" x="14" y="14" rx="1"/><rect width="7" height="7" x="3" y="14" rx="1"/>',
    list: '<line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/>',
    clock: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
    hardDrive: '<line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/>',
    rotateCcw: '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/>',
    refreshCw: '<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>',
    triangleAlert: '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
    circleX: '<circle cx="12" cy="12" r="10"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>',
    circleCheck: '<circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/>',
    panelLeft: '<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/>',
    history: '<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/>',
    filePlus: '<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M12 18v-6"/><path d="M9 15h6"/>'
  };
  function svg(name) {
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICON_PATHS[name] || ICON_PATHS.file}</svg>`;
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
    return svg(theme === 'system' ? 'monitor' : theme === 'dark' ? 'moon' : 'sun');
  }

  /* Backend API calls and error handling. */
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

  /* Shared helper functions for formatting and DOM work. */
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

  function slugify(s) {
    return String(s).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '') || 'folder';
  }

  function avatarMark(size) {
    const u = state.user || {};
    if (u.avatar_url) {
      return `<span class="avatar-img" style="width:${size}px;height:${size}px"><img src="${u.avatar_url}?v=${state.avatarBust || 1}" alt="" loading="lazy"></span>`;
    }
    return `<span class="avatar">${esc(u.username ? u.username.slice(0, 1).toUpperCase() : '?')}</span>`;
  }

  function fileIcon(name, mime) {
    if (mime && mime.startsWith('image/')) return svg('image');
    if (mime && mime.startsWith('video/')) return svg('video');
    if (mime && mime.startsWith('audio/')) return svg('music');
    const ext = (name.split('.').pop() || '').toLowerCase();
    const map = { pdf: 'fileText', zip: 'archive', rar: 'archive', '7z': 'archive', tar: 'archive', gz: 'archive', doc: 'fileText', docx: 'fileText', txt: 'fileText', md: 'fileText', xls: 'table', xlsx: 'table', ppt: 'presentation', pptx: 'presentation', mp3: 'music', wav: 'music', mp4: 'video', avi: 'video', jpg: 'image', jpeg: 'image', png: 'image', gif: 'image', webp: 'image', svg: 'image' };
    return svg(map[ext] || 'file');
  }

  function toast(msg, kind = 'info') {
    const el = document.createElement('div');
    el.className = 'toast ' + (kind === 'error' ? 'error' : kind === 'success' ? 'success' : '');
    el.textContent = msg;
    $('#toasts').appendChild(el);
    setTimeout(() => { el.style.opacity = '0'; el.style.transition = 'opacity .3s'; }, 2600);
    setTimeout(() => el.remove(), 3000);
  }

  async function copyText(text) {
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      try { await navigator.clipboard.writeText(text); return; } catch (_) {}
    }
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.top = '-1000px';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    const sel = document.getSelection();
    const prevRange = sel && sel.rangeCount > 0 ? sel.getRangeAt(0) : null;
    ta.select();
    ta.setSelectionRange(0, ta.value.length);
    let ok = false;
    try { ok = document.execCommand('copy'); } catch (_) { ok = false; }
    document.body.removeChild(ta);
    if (sel && prevRange) { sel.removeAllRanges(); sel.addRange(prevRange); }
    if (!ok) throw new Error('clipboard_write_failed');
  }

  async function copyShareLink(token) {
    const url = new URL(`/s/${token}`, window.location.origin).href;
    try {
      await copyText(url);
      toast(t('copied'), 'success');
    } catch (err) {
      console.error('Failed to copy shared link:', err);
      toast(t('copyFailed'), 'error');
    }
  }

  let __modalClosing = null;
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
    if (!ov) return;
    if (__modalClosing === ov) return;
    __modalClosing = ov;
    ov.classList.add('closing');
    setTimeout(() => { ov.remove(); if (__modalClosing === ov) __modalClosing = null; }, 150);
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

  /* View rendering for browsing, search and special views. */
  async function init() {
    try {
      const data = await api('/api/me');
      state.user = data.user;
      state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
      const route = await parseRoute();
      await applyRoute(route);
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
          <div class="brand"><span class="logo"><img src="/static/logo.svg" alt="" width="28" height="28" onerror="this.style.display='none'"></span><span class="brand-name">${esc(t('appName'))}</span></div>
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
            <div class="field" id="otp-field" style="display:none">
              <label>${esc(t('otpCode'))}</label>
              <input id="auth-otp" type="text" inputmode="numeric" maxlength="6" autocomplete="one-time-code">
            </div>
            <div class="field">
              <label>${esc(t('password'))}</label>
              <input id="auth-password" type="password" autocomplete="current-password" maxlength="128">
            </div>
            <div id="forgot-wrap" style="text-align:right;margin:-4px 0 14px;display:none">
              <button id="forgot-btn" type="button" style="color:var(--accent);font-size:13px;font-weight:500">${esc(t('forgotPassword'))}</button>
            </div>
            <div class="form-error" id="auth-error"></div>
            <button class="btn btn-primary btn-block" type="submit">${esc(t('signIn'))}</button>
          </form>
          <div class="auth-alt">
            <span id="auth-alt-text">${esc(t('noAccount'))}</span>
            <button id="auth-back" type="button" style="display:none">${esc(t('backText'))}</button>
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
    const backBtn = $('#auth-back');
    const otpField = $('#otp-field');
    const otpInput = $('#auth-otp');
    const passField = passInput.closest('.field');
    let pendingVerify = null;

    function setMode(m) {
      mode = m;
      pendingVerify = null;
      backBtn.style.display = 'none';
      backBtn.onclick = null;
      altText.style.display = '';
      toggle.style.display = '';
      otpField.style.display = 'none';
      passField.style.display = '';
      identLabel.style.display = '';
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
      $('#forgot-wrap').style.display = up ? 'none' : '';
      errorEl.textContent = '';
      form.querySelector('button[type=submit]').textContent = t(up ? 'signUp' : 'signIn');
    }

    function setOtpMode() {
      title.textContent = t('otpCode');
      sub.textContent = t('otpSent');
      idField.style.display = 'none';
      emailInput.style.display = 'none';
      identInput.style.display = 'none';
      identLabel.style.display = 'none';
      passField.style.display = 'none';
      $('#forgot-wrap').style.display = 'none';
      otpField.style.display = '';
      form.querySelector('button[type=submit]').textContent = t('verifyCode');
      altText.style.display = 'none';
      toggle.style.display = 'none';
      backBtn.style.display = '';
      backBtn.onclick = () => { pendingVerify = null; setMode(mode); };
      errorEl.textContent = '';
      otpInput.focus();
    }

    toggle.onclick = () => setMode(mode === 'login' ? 'register' : 'login');
    $('#forgot-btn').onclick = e => { e.preventDefault(); openForgotModal(); };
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
          if (data.otp_pending) {
            pendingVerify = { token: data.verify_token };
            setOtpMode();
            return;
          }
          state.user = data.user;
          state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
        } else if (pendingVerify) {
          const code = otpInput.value.trim();
          if (!/^\d{6}$/.test(code)) throw new Error(t('errors.invalidInput'));
          const data = await api('/api/auth/verify-otp', { method: 'POST', json: { token: pendingVerify.token, code } });
          state.user = data.user;
          state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
          pendingVerify = null;
        } else {
          const identifier = identInput.value.trim();
          if (!identifier || !password) throw new Error(t('errors.invalidInput'));
          const data = await api('/api/auth/login', { method: 'POST', json: { identifier, password } });
          if (data.otp_pending) {
            pendingVerify = { token: data.verify_token };
            setOtpMode();
            return;
          }
          state.user = data.user;
          state.quota = { used: data.user.quota_used, total: data.user.quota_bytes };
        }
        // Administrators land in the admin console automatically.
        if (state.user.role === 'super_admin' || state.user.role === 'admin') {
          window.location.href = '/admin';
          return;
        }
        await navigateTo(await parseRoute());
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
    state.view = 'shares';
    state.search = null;
    state.sharesLoading = true;
    state.sharesError = null;
    render();
    try {
      const data = await api('/api/shares');
      state.shares = data.shares || [];
    } catch (err) {
      state.sharesError = err.message;
    } finally {
      state.sharesLoading = false;
      render();
    }
  }

  function renderApp() {
    const quotaPct = state.quota.total ? Math.min(100, Math.round(state.quota.used / state.quota.total * 100)) : 0;
    const quotaLeft = Math.max(0, state.quota.total - state.quota.used);
    const navItems = [
      ['files', 'home', 'folder'],
      ['recent', 'recent', 'clock'],
      ['favorites', 'favorites', 'star'],
      ['shares', 'shares', 'link'],
      ['trash', 'trash', 'trash'],
      ['storage', 'storage', 'hardDrive']
    ];
    const navHtml = navItems.map(([id, label, icon]) => `
      <button class="nav-item ${state.view === id ? 'active' : ''}" data-nav="${id}" title="${esc(t(label))}">
        ${svg(icon)} <span>${esc(t(label))}</span>
      </button>`).join('');
    const mobItems = [['files', 'home', 'folder'], ['recent', 'recent', 'clock'], ['favorites', 'favorites', 'star'], ['shares', 'shares', 'link'], ['trash', 'trash', 'trash']];
    const mobHtml = mobItems.map(([id, label, icon]) => `
      <button class="mob-tab ${state.view === id ? 'active' : ''}" data-nav="${id}" title="${esc(t(label))}">
        ${svg(icon)} <span>${esc(t(label))}</span>
      </button>`).join('');
    app.innerHTML = `
      <div class="topbar">
        <div class="brand"><span class="logo"><img src="/static/logo.svg" alt="" width="28" height="28" onerror="this.style.display='none'"></span><span class="brand-name">${esc(t('appName'))}</span></div>
        <div class="search">
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>
          <input id="search-input" placeholder="${esc(t('searchPlaceholder'))}" value="${state.search ? esc(state.search) : ''}">
          <button class="search-clear icon-btn" id="search-clear" style="display:${state.search ? 'flex' : 'none'}" title="${esc(t('close'))}">${svg('x')}</button>
        </div>
        <div class="top-actions">
          <button class="icon-btn" id="uploads-btn" title="${esc(t('uploads'))}">${svg('upload')}<span class="badge" id="uploads-badge" style="display:none"></span></button>
          <button class="icon-btn" id="theme-btn" title="${esc(t('theme'))}">${themeLabel()}</button>
          <button class="icon-btn" id="lang-btn" title="${esc(t('lang'))}">${lang === 'en' ? 'EN' : 'ID'}</button>
          <button class="icon-btn sidebar-toggle-btn" id="sidebar-toggle" title="${esc(t('collapseSidebar'))}">${svg('panelLeft')}</button>
          <div class="profile-wrap" id="profile-wrap">
            <button class="avatar-btn" id="profile-btn" title="${esc(state.user.username)}" aria-haspopup="true" aria-expanded="false">
              ${avatarMark(26)}
            </button>
            <div class="profile-menu" id="profile-menu" role="menu">
              <button role="menuitem" data-prof="profile">${svg('pencil')} ${esc(t('editProfile'))}</button>
              <button role="menuitem" data-prof="settings">${svg('settings')} ${esc(t('accountSettings'))}</button>
              <button role="menuitem" class="danger" data-prof="logout">${svg('logout')} ${esc(t('logout'))}</button>
            </div>
          </div>
        </div>
      </div>
      <div class="layout" id="layout">
        <aside class="sidebar" id="sidebar">
          <nav class="side-nav">${navHtml}</nav>
          <div class="quota" id="quota-card">
            <div style="font-size:13px;font-weight:600">${esc(t('quotaLabel'))}</div>
            <div class="quota-bar"><div class="quota-fill" style="width:${quotaPct}%"></div></div>
            <div class="quota-label">${esc(formatBytes(state.quota.used))} ${esc(t('of'))} ${esc(formatBytes(state.quota.total))} · ${esc(formatBytes(quotaLeft))} ${esc(t('free'))}</div>
          </div>
          <div class="side-user">${avatarMark(28)} <span>${esc(state.user.username)}</span></div>
        </aside>
        <main class="main" id="main">
          ${renderMain()}
        </main>
        <div class="info-panel" id="info-panel" style="display:none"></div>
      </div>
      <div class="mobile-tabs">${mobHtml}</div>
      <div class="upload-panel" id="upload-panel" style="display:none"></div>
      <div class="fab-wrap" id="fab-wrap">
        <button class="fab" id="fab-btn" aria-label="${esc(t('newMenu'))}" aria-expanded="false">${svg('plus')}</button>
        <div class="fab-menu" id="fab-menu" role="menu">
          <button role="menuitem" data-fab="file">${svg('filePlus')} <span>${esc(t('createFile'))}</span></button>
          <button role="menuitem" data-fab="folder">${svg('folder')} <span>${esc(t('newFolder'))}</span></button>
          <button role="menuitem" data-fab="upload">${svg('upload')} <span>${esc(t('upload'))}</span></button>
        </div>
      </div>`;

    $('#theme-btn').onclick = cycleTheme;
    $('#lang-btn').onclick = cycleLang;
    $('#uploads-btn').onclick = toggleUploadPanel;
    $('#sidebar-toggle').onclick = () => {
      document.querySelector('#sidebar').classList.toggle('collapsed');
      document.querySelector('.layout').classList.toggle('side-collapsed');
    };
    $('#search-clear').onclick = () => { const i = $('#search-input'); i.value = ''; i.focus(); onSearch(''); };
    $('#profile-btn').onclick = e => {
      e.stopPropagation();
      const menu = $('#profile-menu');
      const btn = $('#profile-btn');
      if (!menu.classList.contains('open')) {
        openDropdown(menu, btn);
        btn.setAttribute('aria-expanded', 'true');
      } else {
        closeAllMenus(null);
        btn.setAttribute('aria-expanded', 'false');
      }
    };
    $('#profile-menu').onclick = async e => {
      const item = e.target.closest('[data-prof]');
      if (!item) return;
      e.stopPropagation();
      const act = item.dataset.prof;
      closeAllMenus(null);
      $('#profile-btn').setAttribute('aria-expanded', 'false');
      if (act === 'logout') {
        try { await api('/api/auth/logout', { method: 'POST' }); } catch (_) {}
        state.user = null;
        render();
      } else if (act === 'profile') {
        openProfileModal();
      } else if (act === 'settings') {
        openSettingsModal();
      }
    };
    const fabBtn = $('#fab-btn');
    const fabMenu = $('#fab-menu');
    if (fabBtn) fabBtn.onclick = e => { e.stopPropagation(); toggleFab(); };
    if (fabMenu) fabMenu.onclick = async e => {
      const btn = e.target.closest('[data-fab]');
      if (!btn) return;
      e.stopPropagation();
      const act = btn.dataset.fab;
      closeFab();
      if (act === 'upload') { $('#file-input').click(); return; }
      if (act === 'folder') { onNewFolder(); return; }
      if (act === 'file') {
        const name = await inputModal(t('createFile'), t('fileName'));
        if (!name) return;
        try {
          await api('/api/files/create', { method: 'POST', json: { name, parent_id: state.folder } });
          await loadBrowse(state.folder);
          render();
          toast(t('fileCreated'), 'success');
        } catch (err) { toast(err.message, 'error'); }
      }
    };
    if (!window.__fabBound) {
      window.__fabBound = true;
      document.addEventListener('click', e => { if (fabOpen && !e.target.closest('#fab-wrap')) closeFab(); });
    }
    $('#file-input').onchange = e => {
      const files = Array.from(e.target.files || []);
      e.target.value = '';
      files.forEach(enqueueUpload);
    };
    document.querySelectorAll('[data-nav]').forEach(el => {
      el.onclick = async () => {
        try { await goNav(el.dataset.nav); } catch (e) { toast(e.message, 'error'); }
      };
    });

    const mainEl = $('#main');
    ['dragenter', 'dragover'].forEach(ev => mainEl.addEventListener(ev, e => {
      e.preventDefault(); mainEl.classList.add('drop');
    }));
    ['dragleave', 'drop'].forEach(ev => mainEl.addEventListener(ev, e => { e.preventDefault(); mainEl.classList.remove('drop'); }));
    mainEl.addEventListener('drop', e => {
      const files = Array.from(e.dataTransfer.files || []);
      if (files.length) files.forEach(enqueueUpload);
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

  function renderMain() {
    if (state.search !== null) return renderSearchResults();
    if (state.view === 'recent') return renderRecentView();
    if (state.view === 'favorites') return renderFavoritesView();
    if (state.view === 'trash') return renderTrashView();
    if (state.view === 'storage') return renderStorageView();
    if (state.view === 'shares') return renderSharesView();
    return renderFilesView();
  }

  /* URL-based navigation: every view and folder has a real path under /app. */

  async function resolveSlug(parentId, slug) {
    const q = parentId ? `?folder_id=${parentId}` : '';
    const data = await api('/api/browse' + q);
    const hit = (data.items || []).find(n => n.kind === 'folder' && slugify(n.name) === slug);
    return hit ? hit.id : null;
  }

  async function parseRoute() {
    const p = (window.location.pathname || '').split('/').filter(Boolean);
    if (p[0] !== 'app') return { view: 'files', folder: null };
    if (p.length === 1) return { view: 'files', folder: null };
    const viewMap = { recent: 'recent', favorites: 'favorites', shared: 'shares', trash: 'trash', storage: 'storage' };
    if (p.length === 2) {
      if (p[1] === 'files') return { view: 'files', folder: null };
      if (viewMap[p[1]]) return { view: viewMap[p[1]] };
      return { view: 'files', folder: null };
    }
    if (p[1] === 'files' && p[2] === 'folder') {
      const segs = p.slice(3);
      let folder = null;
      for (const seg of segs) {
        const m = seg.match(/^(\d+)-?/);
        if (m) { folder = Number(m[1]); continue; }
        const id = await resolveSlug(folder, seg);
        if (!id) break;
        folder = id;
      }
      return { view: 'files', folder };
    }
    return { view: 'files', folder: null };
  }

  function routeUrl(route) {
    const viewIds = { recent: 'recent', favorites: 'favorites', shares: 'shared', trash: 'trash', storage: 'storage' };
    if (route.view === 'files') {
      if (!route.folder) return '/app/files';
      const idx = (state.path || []).findIndex(p => p.id === route.folder);
      let segs;
      if (idx >= 0) {
        segs = state.path.slice(0, idx + 1).map(p => `${p.id}-${slugify(p.name)}`);
      } else {
        segs = [
          ...(state.path || []).map(p => `${p.id}-${slugify(p.name)}`),
          `${route.folder}-${slugify(route.name || 'folder')}`
        ];
      }
      return '/app/files/folder/' + segs.join('/');
    }
    return '/app/' + (viewIds[route.view] || 'files');
  }

  async function applyRoute(route) {
    closeInfoPanel();
    state.search = null;
    if (route.view === 'files') { await loadBrowse(route.folder); return; }
    if (route.view === 'shares') { await loadShares(); return; }
    if (route.view === 'storage') {
      const data = await api('/api/storage');
      state.view = 'storage';
      state.storage = data;
      return;
    }
    const urlMap = { recent: '/api/recent', favorites: '/api/favorites', trash: '/api/trash' };
    const data = await api(urlMap[route.view]);
    state.view = route.view;
    state.items = (data.items || []).map(n => ({ ...n, favorite: route.view === 'favorites' ? true : !!n.favorite }));
    state.path = [];
    state.quota = state.quota;
  }

  async function navigateTo(route) {
    const url = routeUrl(route);
    if (url !== window.location.pathname) history.pushState(null, '', url);
    await applyRoute(route);
    render();
  }

  async function goNav(view) {
    if (view === 'files') return navigateTo({ view: 'files', folder: null });
    if (view === 'storage' || view === 'shares' || view === 'recent' || view === 'favorites' || view === 'trash') {
      return navigateTo({ view });
    }
  }

  window.addEventListener('popstate', async () => {
    try { const r = await parseRoute(); await applyRoute(r); render(); } catch (e) { toast(e.message, 'error'); }
  });

  function renderFilesView() {
    const crumbs = state.path.map((p, i) => {
      const last = i === state.path.length - 1;
      if (last) return `<span class="current">${esc(p.name)}</span>`;
      return `<button data-crumb="${p.id}">${esc(p.name)}</button>`;
    });
    const crumbsHtml = `
      <button data-crumb="">${esc(t('myFiles'))}</button>
      ${state.path.length ? '<span class="sep">/</span>' : ''}
      ${crumbs.join('<span class="sep">/</span>')}`;

    const viewBtn = `
      <div class="view-toggle">
        <button class="icon-btn ${!state.grid ? 'active' : ''}" id="view-list" title="${esc(t('listView'))}">${svg('list')}</button>
        <button class="icon-btn ${state.grid ? 'active' : ''}" id="view-grid" title="${esc(t('gridView'))}">${svg('grid')}</button>
      </div>`;

    const toolbar = `
      <div class="files-toolbar">
        <div class="crumbs">${crumbsHtml}</div>
        ${viewBtn}
      </div>`;

    if (!state.items.length) {
      return `
        ${toolbar}
        <div class="panel"><div class="empty">
          <div class="big">${svg('folderOpen')}</div>
          <h3>${esc(t('empty'))}</h3>
          <p>${esc(t('emptyHint'))}</p>
        </div></div>`;
    }

    if (state.grid) {
      const cards = state.items.map(node => {
        const isFolder = node.kind === 'folder';
        const icon = isFolder ? svg('folder') : fileIcon(node.name, node.mime_type);
        const img = (!isFolder && ['image', 'video'].includes(classifyNode(node))) ? `
          <div class="grid-thumb">
            <img src="/api/nodes/${node.id}/media" alt="${esc(node.name)}" loading="lazy" onerror="this.remove()">
            <span class="grid-thumb-icon">${icon}</span>
          </div>` : `
          <div class="grid-thumb grid-thumb-plain">${icon}</div>`;
        return `
          <div class="grid-card" data-id="${node.id}" data-kind="${node.kind}" title="${esc(node.name)}">
            ${img}
            <div class="grid-name">${esc(node.name)}</div>
            <div class="grid-size">${isFolder ? '—' : esc(formatBytes(node.size_bytes))}</div>
          </div>`;
      }).join('');
      return `
        ${toolbar}
        <div class="panel"><div class="file-grid">${cards}</div></div>`;
    }

    const rows = state.items.map(node => {
      const isFolder = node.kind === 'folder';
      const icon = isFolder ? svg('folder') : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row ${state.sel === node.id ? 'selected' : ''}" data-id="${node.id}" data-kind="${node.kind}">
          <button class="icon-btn fav-btn ${node.favorite ? 'on' : ''}" data-fav="${node.id}" title="${esc(node.favorite ? t('unfav') : t('fav'))}">${svg('star')}</button>
          <div class="file-main">
            <span class="file-icon">${icon}</span>
            <span class="file-name">${esc(node.name)}</span>
          </div>
          <div class="file-size">${isFolder ? '—' : esc(formatBytes(node.size_bytes))}</div>
          <div class="file-date">${esc(formatDate(node.updated_at))}</div>
          <button class="icon-btn info-btn" data-info="${node.id}" title="${esc(t('info'))}">${svg('info')}</button>
          <div class="file-actions">
            <button class="icon-btn row-menu-btn" data-menu="${node.id}" title="${esc(t('actions'))}">${svg('more')}</button>
            <div class="row-menu" data-menu-panel="${node.id}">
              ${`<button data-action="download" data-id="${node.id}">${svg('download')} ${esc(t('download'))}</button>`}
              <button data-action="open" data-id="${node.id}">${svg(isFolder ? 'folderOpen' : 'fileText')} ${esc(t('open'))}</button>
              <button data-action="rename" data-id="${node.id}">${svg('pencil')} ${esc(t('rename'))}</button>
              <button data-action="move" data-id="${node.id}">${svg('folderOpen')} ${esc(t('move'))}</button>
              <button data-action="copy" data-id="${node.id}">${svg('copy')} ${esc(t('copy'))}</button>
              ${isFolder ? '' : `<button data-action="share" data-id="${node.id}">${svg('link')} ${esc(t('share'))}</button>`}
              <button class="danger" data-action="delete" data-id="${node.id}">${svg('trash')} ${esc(t('delete'))}</button>
            </div>
          </div>
        </div>`;
    }).join('');

    return `
      ${toolbar}
      <div class="panel">
        <div class="table-head">
          <div class="col-fav"></div>
          <div>${esc(t('name'))}</div>
          <div class="col-size">${esc(t('size'))}</div>
          <div class="col-date">${esc(t('modified'))}</div>
          <div class="col-info"></div>
          <div></div>
        </div>
        ${rows}
      </div>`;
  }

  function renderSearchResults() {
    const f = state.filters;
    const catOpts = ['code', 'images', 'videos', 'audio', 'docs', 'archives', 'other'].map(c => {
      const lbl = t('cat' + c.charAt(0).toUpperCase() + c.slice(1));
      return `<option value="${c}" ${f.type === c ? 'selected' : ''}>${esc(lbl)}</option>`;
    }).join('');
    const filterBar = `
      <div class="search-filters">
        <select id="f-type" title="${esc(t('typeAll'))}">
          <option value="">${esc(t('typeAll'))}</option>
          ${catOpts}
        </select>
        <input id="f-ext" placeholder="ext" value="${esc(f.ext)}" spellcheck="false" autocapitalize="none" title="${esc(t('type'))}">
        <input id="f-min" type="number" min="0" placeholder="${esc(t('minSize'))}" value="${esc(f.min)}">
        <input id="f-max" type="number" min="0" placeholder="${esc(t('maxSize'))}" value="${esc(f.max)}">
        <label class="chk"><input type="checkbox" id="f-content" ${f.content ? 'checked' : ''}> ${esc(t('contentSearch'))}</label>
        <button class="btn btn-ghost" id="f-reset" style="padding:6px 10px;font-size:13px">${esc(t('clearFilters'))}</button>
      </div>`;

    if (!state.items.length) {
      return filterBar + `<div class="panel"><div class="empty"><div class="big">${svg('search')}</div><h3>${esc(t('searchEmpty'))}</h3></div></div>`;
    }
    const rows = state.items.map(node => {
      const icon = node.kind === 'folder' ? svg('folder') : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row" data-id="${node.id}" data-kind="${node.kind}">
          <button class="icon-btn fav-btn ${node.favorite ? 'on' : ''}" data-fav="${node.id}" title="${esc(node.favorite ? t('unfav') : t('fav'))}">${svg('star')}</button>
          <div class="file-main"><span class="file-icon">${icon}</span><span class="file-name">${esc(node.name)}</span></div>
          <div class="file-size">${node.kind === 'folder' ? '—' : esc(formatBytes(node.size_bytes))}</div>
          <div class="file-date">${esc(formatDate(node.updated_at))}</div>
          <button class="icon-btn info-btn" data-info="${node.id}" title="${esc(t('info'))}">${svg('info')}</button>
          <div class="file-actions">
            <button class="icon-btn row-menu-btn" data-menu="${node.id}">${svg('more')}</button>
            <div class="row-menu" data-menu-panel="${node.id}">
              ${`<button data-action="download" data-id="${node.id}">${svg('download')} ${esc(t('download'))}</button>`}
              <button data-action="open" data-id="${node.id}">${svg(node.kind === 'folder' ? 'folderOpen' : 'fileText')} ${esc(t('open'))}</button>
              <button data-action="copy" data-id="${node.id}">${svg('copy')} ${esc(t('copy'))}</button>
              ${node.kind === 'folder' ? '' : `<button data-action="share" data-id="${node.id}">${svg('link')} ${esc(t('share'))}</button>`}
              <button class="danger" data-action="delete" data-id="${node.id}">${svg('trash')} ${esc(t('delete'))}</button>
            </div>
          </div>
        </div>`;
    }).join('');
    return `
      ${filterBar}
      <div class="panel">
        <div class="table-head"><div class="col-fav"></div><div>${esc(t('name'))}</div><div class="col-size">${esc(t('size'))}</div><div class="col-date">${esc(t('modified'))}</div><div class="col-info"></div><div></div></div>
        ${rows}
      </div>`;
  }

  function renderSharesView() {
    if (state.sharesLoading) {
      return `
        <div class="panel">
          <div class="share-list">
            ${Array.from({ length: 4 }).map(() => `
              <div class="share-card skeleton-share">
                <div class="share-info">
                  <div class="sk-bar sk-name"></div>
                  <div class="sk-bar sk-meta"></div>
                </div>
                <div class="sk-circ"></div>
              </div>`).join('')}
          </div>
        </div>`;
    }
    if (state.sharesError) {
      return `
        <div class="panel">
          <div class="empty">
            <div class="big">${svg('triangleAlert')}</div>
            <h3>${esc(state.sharesError)}</h3>
            <button class="btn btn-primary" id="retry-shares">${esc(t('retry'))}</button>
          </div>
        </div>`;
    }
    if (!state.shares.length) {
      return `<div class="panel"><div class="empty"><div class="big">${svg('link')}</div><h3>${esc(t('noShares'))}</h3><p>${esc(t('noSharesHint'))}</p></div></div>`;
    }
    const cards = state.shares.map(sh => {
      const left = sh.max_downloads == null ? '∞' : Math.max(0, sh.max_downloads - sh.download_count);
      const expire = sh.expires_at ? formatDate(sh.expires_at) : '—';
      const meta = `${sh.download_count} / ${left} · ${esc(expire)}${sh.has_password ? ` · ${svg('key')}` : ''}${!sh.allow_download ? ` · ${svg('circleX')}` : ''}`;
      return `
        <div class="share-card">
          <div class="share-info">
            <div class="share-name">${esc(sh.file_name)}</div>
            <div class="share-meta">${meta}</div>
          </div>
          <button class="row-menu-btn icon-btn" data-menu="share-${esc(sh.token)}" aria-label="${esc(t('actions'))}" aria-haspopup="true" aria-expanded="false">${svg('more')}</button>
          <div class="row-menu" data-menu-panel="share-${esc(sh.token)}" role="menu">
            <button role="menuitem" data-action="copy-share" data-token="${esc(sh.token)}">${svg('copy')} ${esc(t('copyLink'))}</button>
            <button role="menuitem" class="danger" data-action="revoke-share" data-token="${esc(sh.token)}">${svg('x')} ${esc(t('revoke'))}</button>
          </div>
        </div>`;
    }).join('');
    return `<div class="panel"><div class="share-list">${cards}</div></div>`;
  }

  /* File information side panel. */

  function closeInfoPanel() {
    state.sel = null;
    const p = document.querySelector('#info-panel');
    if (p) p.style.display = 'none';
    document.querySelectorAll('.file-row.selected').forEach(r => r.classList.remove('selected'));
  }

  function openInfoPanel(id) {
    const node = state.items.find(n => n.id === id);
    if (!node) return;
    state.sel = id;
    document.querySelectorAll('.file-row.selected').forEach(r => r.classList.remove('selected'));
    const panel = document.querySelector('#info-panel');
    if (!panel) return;
    const isFolder = node.kind === 'folder';
    const name = node.name;
    const pathStr = state.path.length ? state.path.map(p => p.name).join(' / ') : t('myFiles');
    panel.style.display = 'block';
    panel.innerHTML = `
      <h3>${esc(name)}</h3>
      <div class="info-row"><span>${esc(t('type'))}</span><strong>${esc(isFolder ? t('folderType') : (node.mime_type || t('unknown')))}</strong></div>
      <div class="info-row"><span>${esc(t('size'))}</span><strong>${esc(isFolder ? '—' : formatBytes(node.size_bytes))}</strong></div>
      <div class="info-row"><span>${esc(t('location'))}</span><strong>${esc(pathStr)}</strong></div>
      <div class="info-row"><span>${esc(t('owner'))}</span><strong>${esc(state.user.username)}</strong></div>
      <div class="info-row"><span>${esc(t('created'))}</span><strong>${esc(formatDate(node.created_at))}</strong></div>
      <div class="info-row"><span>${esc(t('modified'))}</span><strong>${esc(formatDate(node.updated_at))}</strong></div>
      ${node.deleted_at ? `<div class="info-row"><span>${esc(t('deleted'))}</span><strong>${esc(formatDate(node.deleted_at))}</strong></div>` : ''}
      <div class="info-actions">
        <button class="btn btn-ghost" data-info-act="fav" data-id="${node.id}">${svg('star')} ${esc(node.favorite ? t('unfav') : t('fav'))}</button>
        ${`<button class="btn btn-ghost" data-info-act="download" data-id="${node.id}">${svg('download')} ${esc(t('download'))}</button>`}
        <button class="btn btn-ghost" data-info-act="rename" data-id="${node.id}">${svg('pencil')} ${esc(t('rename'))}</button>
        ${isFolder ? '' : `<button class="btn btn-ghost" data-info-act="share" data-id="${node.id}">${svg('link')} ${esc(t('share'))}</button>`}
        ${isFolder ? '' : `<button class="btn btn-ghost" data-info-act="versions" data-id="${node.id}">${svg('history')} ${esc(t('versions'))}</button>`}
        <button class="btn btn-ghost" data-info-act="copy" data-id="${node.id}">${svg('copy')} ${esc(t('copy'))}</button>
        <button class="btn btn-danger" data-info-act="delete" data-id="${node.id}">${svg('trash')} ${esc(t('delete'))}</button>
        <button class="btn btn-ghost" data-info-act="close">${esc(t('close'))}</button>
      </div>`;
  }

  /* Views for recent files, favorites, trash and storage usage. */

  function renderSubList(titleKey, emptyKey) {
    if (!state.items.length) {
      return `
        <div class="subhead"><h2>${esc(t(titleKey))}</h2></div>
        <div class="panel"><div class="empty"><div class="big">${svg('folderOpen')}</div><h3>${esc(t(emptyKey))}</h3></div></div>`;
    }
    const rows = state.items.map(node => {
      const isFolder = node.kind === 'folder';
      const icon = isFolder ? svg('folder') : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row" data-id="${node.id}" data-kind="${node.kind}">
          <button class="icon-btn fav-btn ${node.favorite ? 'on' : ''}" data-fav="${node.id}" title="${esc(node.favorite ? t('unfav') : t('fav'))}">${svg('star')}</button>
          <div class="file-main"><span class="file-icon">${icon}</span><span class="file-name">${esc(node.name)}</span></div>
          <div class="file-size">${isFolder ? '—' : esc(formatBytes(node.size_bytes))}</div>
          <div class="file-date">${esc(formatDate(node.updated_at))}</div>
          <button class="icon-btn info-btn" data-info="${node.id}" title="${esc(t('info'))}">${svg('info')}</button>
          <div class="file-actions">
            <button class="icon-btn row-menu-btn" data-menu="${node.id}">${svg('more')}</button>
            <div class="row-menu" data-menu-panel="${node.id}">
              ${`<button data-action="download" data-id="${node.id}">${svg('download')} ${esc(t('download'))}</button>`}
              <button data-action="open" data-id="${node.id}">${svg(isFolder ? 'folderOpen' : 'fileText')} ${esc(t('open'))}</button>
              <button data-action="rename" data-id="${node.id}">${svg('pencil')} ${esc(t('rename'))}</button>
              <button data-action="copy" data-id="${node.id}">${svg('copy')} ${esc(t('copy'))}</button>
              ${isFolder ? '' : `<button data-action="share" data-id="${node.id}">${svg('link')} ${esc(t('share'))}</button>`}
              <button class="danger" data-action="delete" data-id="${node.id}">${svg('trash')} ${esc(t('delete'))}</button>
            </div>
          </div>
        </div>`;
    }).join('');
    return `
      <div class="subhead"><h2>${esc(t(titleKey))}</h2></div>
      <div class="panel">
        <div class="table-head"><div class="col-fav"></div><div>${esc(t('name'))}</div><div class="col-size">${esc(t('size'))}</div><div class="col-date">${esc(t('modified'))}</div><div class="col-info"></div><div></div></div>
        ${rows}
      </div>`;
  }

  function renderRecentView() { return renderSubList('recent', 'recentEmpty'); }
  function renderFavoritesView() { return renderSubList('favorites', 'favEmpty'); }

  function renderTrashView() {
    const head = `
      <div class="subhead">
        <h2>${esc(t('trash'))}</h2>
        ${state.items.length ? `<button class="btn btn-danger" id="empty-trash-btn">${svg('trash')} ${esc(t('emptyTrash'))}</button>` : ''}
      </div>`;
    if (!state.items.length) {
      return head + `<div class="panel"><div class="empty"><div class="big">${svg('trash')}</div><h3>${esc(t('trashEmpty'))}</h3></div></div>`;
    }
    const rows = state.items.map(node => {
      const isFolder = node.kind === 'folder';
      const icon = isFolder ? svg('folder') : fileIcon(node.name, node.mime_type);
      return `
        <div class="file-row trash-row" data-id="${node.id}" data-kind="${node.kind}">
          <div class="file-main"><span class="file-icon">${icon}</span><span class="file-name">${esc(node.name)}</span></div>
          <div class="file-date">${esc(formatDate(node.deleted_at || node.updated_at))}</div>
          <div class="trash-actions">
            <button class="btn btn-ghost" data-trash="restore" data-id="${node.id}" style="padding:6px 10px;font-size:13px">${svg('rotateCcw')} ${esc(t('restore'))}</button>
            <button class="btn btn-danger" data-trash="purge" data-id="${node.id}" style="padding:6px 10px;font-size:13px">${svg('trash')} ${esc(t('purge'))}</button>
          </div>
        </div>`;
    }).join('');
    return head + `
      <div class="panel">
        <div class="table-head trash-head"><div>${esc(t('name'))}</div><div>${esc(t('deleted'))}</div><div>${esc(t('actions'))}</div><div></div></div>
        ${rows}
      </div>`;
  }

  function renderStorageView() {
    const s = state.storage || { used: 0, total: 0, free: 0, files: 0, folders: 0, by_type: {} };
    const pct = s.total ? Math.min(100, Math.round(s.used / s.total * 100)) : 0;
    const cats = [
      ['code', t('catCode')], ['images', t('catImages')], ['videos', t('catVideos')],
      ['audio', t('catAudio')], ['docs', t('catDocs')], ['archives', t('catArchives')], ['other', t('catOther')]
    ];
    const typeRows = cats.map(([k, lbl]) => `
      <div class="storage-type"><span>${esc(lbl)}</span><b>${esc(formatBytes(s.by_type[k] || 0))}</b></div>`).join('');
    return `
      <div class="subhead"><h2>${esc(t('storage'))}</h2></div>
      <div class="storage-grid">
        <div class="storage-card"><div class="num">${esc(formatBytes(s.used))}</div><div class="lbl">${esc(t('quotaLabel'))}</div>
          <div class="storage-bar"><div class="storage-fill" style="width:${pct}%"></div></div>
          <div class="storage-type"><span>${esc(t('free'))}</span><b>${esc(formatBytes(s.free))}</b></div>
        </div>
        <div class="storage-card"><div class="num">${s.files}</div><div class="lbl">${esc(t('filesCount'))}</div></div>
        <div class="storage-card"><div class="num">${s.folders}</div><div class="lbl">${esc(t('foldersCount'))}</div></div>
        <div class="storage-card"><div class="num">${esc(formatBytes(s.total))}</div><div class="lbl">${esc(t('of'))} ${esc(t('quotaLabel'))}</div></div>
      </div>
      <div class="panel" style="margin-top:16px"><div class="storage-types">${typeRows}</div></div>`;
  }

  /* Upload queue with progress tracking, cancel and retry. */

  const uploads = [];

  function renderUploads() {
    const panel = document.querySelector('#upload-panel');
    const badge = document.querySelector('#uploads-badge');
    if (badge) {
      const active = uploads.filter(u => u.status === 'uploading').length;
      badge.style.display = active ? 'flex' : 'none';
      badge.textContent = active;
    }
    if (!panel) return;
    if (!uploads.length) { panel.style.display = 'none'; return; }
    const items = uploads.map((u, i) => {
      const pct = Math.round(u.progress);
      const statusIcon = u.status === 'done' ? svg('circleCheck') : u.status === 'failed' ? svg('circleX') : u.status === 'cancelled' ? svg('circleX') : svg('upload');
      const statusText = u.status === 'done' ? t('done') : u.status === 'failed' ? t('failed') : u.status === 'cancelled' ? t('cancel') : `${t('uploading')} ${pct}%`;
      return `
        <div class="upload-item" data-up="${i}">
          <div class="upload-name" title="${esc(u.name)}">${esc(u.name)}</div>
          <div class="upload-progress"><div class="fill" style="width:${pct}%"></div></div>
          <div class="upload-status">${statusIcon} ${esc(statusText)}</div>
          ${u.status === 'uploading' ? `<button class="icon-btn" data-up-act="cancel" data-i="${i}" title="${esc(t('cancel'))}">${svg('x')}</button>` : ''}
          ${u.status === 'failed' ? `<button class="icon-btn" data-up-act="retry" data-i="${i}" title="${esc(t('retry'))}">${svg('refreshCw')}</button>` : ''}
        </div>`;
    }).join('');
    panel.innerHTML = `
      <div class="upload-panel-head"><span>${esc(t('uploadPanel'))}</span><button class="icon-btn" id="upload-panel-close">${svg('x')}</button></div>
      <div class="upload-list">${items}</div>`;
    panel.querySelector('#upload-panel-close').onclick = () => { panel.style.display = 'none'; };
    panel.querySelectorAll('[data-up-act]').forEach(btn => {
      btn.onclick = () => {
        const u = uploads[Number(btn.dataset.i)];
        if (!u) return;
        if (btn.dataset.upAct === 'cancel' && u.xhr) { try { u.xhr.abort(); } catch (_) {} u.status = 'cancelled'; renderUploads(); }
        if (btn.dataset.upAct === 'retry') {
          u.status = 'uploading'; u.progress = 0; u.error = null;
          uploadOne(u);
        }
      };
    });
  }

  function toggleUploadPanel() {
    const panel = document.querySelector('#upload-panel');
    if (!panel) return;
    const show = panel.style.display === 'none';
    panel.style.display = show ? 'block' : 'none';
    if (show) renderUploads();
  }

  function enqueueUpload(file) {
    const u = { name: file.name, file, progress: 0, status: 'uploading', xhr: null, error: null };
    uploads.push(u);
    renderUploads();
    uploadOne(u);
  }

  function uploadOne(u) {
    const fd = new FormData();
    if (state.folder) fd.append('parent_id', state.folder);
    fd.append('file', u.file);
    const xhr = new XMLHttpRequest();
    u.xhr = xhr;
    const csrf = getCookie('csrf');
    xhr.open('POST', '/api/files');
    if (csrf) xhr.setRequestHeader('X-CSRF-Token', csrf);
    xhr.upload.onprogress = e => {
      if (e.lengthComputable) { u.progress = e.loaded / e.total * 100; renderUploads(); }
    };
    xhr.onload = () => {
      let data = null;
      try { data = JSON.parse(xhr.responseText); } catch (_) {}
      if (xhr.status >= 200 && xhr.status < 300) {
        u.status = 'done'; u.progress = 100;
        toast(`${t('fileUploaded')}: ${u.name}`, 'success');
      } else {
        u.status = 'failed'; u.error = data && data.error ? data.error : t('uploadFailed');
      }
      u.xhr = null;
      renderUploads();
      if (state.search === null) { loadBrowse(state.folder).then(render).catch(() => {}); }
    };
    xhr.onerror = () => { u.status = 'failed'; u.error = t('uploadFailed'); u.xhr = null; renderUploads(); };
    xhr.onabort = () => { u.status = 'cancelled'; u.xhr = null; renderUploads(); };
    xhr.send(fd);
  }

  /* Version history modal, diff viewer and restore flow. */

  async function openVersions(node) {
    let data;
    try { data = await api(`/api/nodes/${node.id}/versions`); }
    catch (err) { toast(err.message, 'error'); return; }
    const versions = data.versions || [];
    const isFirst = versions.length === 0;
    const ov = openModal(`
      <div class="modal modal-versions">
        <h2>${esc(t('versions'))} · ${esc(node.name)}</h2>
        ${isFirst ? `<p style="color:var(--text-dim);font-size:14px;margin-bottom:14px">${esc(t('noVersions'))}</p>` : ''}
        <div class="version-list">
          ${versions.map(v => `
            <div class="version-item">
              <div>
                <div class="version-num">v${v.version_number}</div>
                <div class="version-meta">${esc(formatBytes(v.size_bytes))} · ${esc(formatDate(v.created_at))}</div>
              </div>
              <div class="version-actions">
                <button class="btn btn-ghost" data-v="preview" data-id="${v.id}" style="padding:6px 10px;font-size:13px">${esc(t('compare'))}</button>
                <button class="btn btn-primary" data-v="restore" data-id="${v.id}" style="padding:6px 10px;font-size:13px">${esc(t('restore'))}</button>
              </div>
            </div>`).join('')}
        </div>
        <div class="modal-actions"><button class="btn btn-ghost" data-close>${esc(t('close'))}</button></div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
    ov.querySelectorAll('[data-v]').forEach(btn => {
      btn.onclick = async () => {
        const vid = Number(btn.dataset.id);
        const act = btn.dataset.v;
        if (act === 'restore') {
          const ok = await confirmModal(t('versions'), t('restoreConfirm'), t('restore'), true);
          if (!ok) return;
          try {
            await api(`/api/nodes/${node.id}/versions/${vid}`, { method: 'POST' });
            closeModal();
            toast(t('restored'), 'success');
            if (state.search === null) { await loadBrowse(state.folder); render(); }
          } catch (err) { toast(err.message, 'error'); }
          return;
        }
        if (act === 'preview') {
          try { await openDiffModal(node, vid); } catch (err) { toast(err.message, 'error'); }
        }
      };
    });
  }

  async function openDiffModal(node, vid) {
    let content;
    try { content = await api(`/api/nodes/${node.id}/versions/${vid}`); } catch (err) { throw err; }
    await loadCodemirror();
    const ov = openModal(`
      <div class="modal modal-diff">
        <h2>${esc(t('diffTitle'))} · ${esc(node.name)}</h2>
        <div class="diff-panes">
          <div class="diff-pane"><div class="diff-label">${esc(t('current'))}</div><textarea id="diff-current"></textarea></div>
          <div class="diff-pane"><div class="diff-label">v${vid}</div><textarea id="diff-version"></textarea></div>
        </div>
        <div class="modal-actions"><button class="btn btn-ghost" data-close>${esc(t('close'))}</button></div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
    let cur = '';
    try { cur = (await api(`/api/nodes/${node.id}/content`)).content; } catch (_) {}
    const cmOpts = {
      mode: langForName(node.name) || null, lineNumbers: true, readOnly: true,
      lineWrapping: false, viewportMargin: Infinity, spellcheck: false
    };
    const cmCur = CodeMirror.fromTextArea(ov.querySelector('#diff-current'), cmOpts);
    const cmVer = CodeMirror.fromTextArea(ov.querySelector('#diff-version'), cmOpts);
    cmCur.setValue(cur);
    cmVer.setValue(content.content);
    cmCur.refresh();
    cmVer.refresh();
    ov.querySelectorAll('.CodeMirror').forEach(cm => { cm.style.height = '220px'; });
  }

  let fabOpen = false;
  function setFab(open) {
    fabOpen = open;
    const b = $('#fab-btn'); const m = $('#fab-menu');
    if (!b || !m) return;
    b.classList.toggle('open', open);
    b.setAttribute('aria-expanded', String(open));
    m.classList.toggle('open', open);
  }
  function toggleFab() { setFab(!fabOpen); }
  function closeFab() { setFab(false); }

  let menusBound = false;

  function closeAllMenus(except) {
    document.querySelectorAll('.row-menu.open, .profile-menu.open').forEach(m => {
      if (m !== except) {
        m.classList.add('closing');
        m.classList.remove('open');
        setTimeout(() => m.classList.remove('closing'), 130);
      }
    });
    const pb = document.querySelector('#profile-btn');
    if (pb) pb.setAttribute('aria-expanded', 'false');
  }

  function openDropdown(menu, anchor) {
    closeAllMenus(menu);
    menu.classList.remove('closing');
    menu.classList.add('open');
    const r = anchor.getBoundingClientRect();
    const margin = 8;
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    // Fit the menu inside the viewport; let it scroll if it is taller than the viewport.
    menu.style.maxHeight = Math.max(120, vh - margin * 2) + 'px';
    const mh = menu.offsetHeight;
    const mw = menu.offsetWidth;
    // Horizontal: align the right edge of the menu with the anchor's right edge,
    // but never push it outside the viewport.
    let left = Math.max(margin, Math.min(r.right - mw, vw - mw - margin));
    // Vertical: open below the anchor when it fits, otherwise flip up.
    let top = r.bottom + 6;
    const roomBelow = vh - margin - top;
    const roomAbove = r.top - margin - 6;
    if (roomBelow < mh && roomAbove >= Math.min(mh, roomBelow + 60)) {
      top = Math.max(margin, r.top - mh - 6);
    } else {
      top = Math.min(Math.max(margin, top), vh - margin - Math.min(mh, vh - margin * 2));
    }
    menu.style.left = left + 'px';
    menu.style.top = top + 'px';
    menu.style.visibility = '';
  }

  function wireRows() {
    if (!menusBound) {
      menusBound = true;
      document.addEventListener('click', e => {
        if (!e.target.closest('.row-menu-btn') && !e.target.closest('.row-menu') &&
            !e.target.closest('#profile-btn') && !e.target.closest('.profile-menu')) {
          closeAllMenus(null);
        }
      });
      window.addEventListener('scroll', () => closeAllMenus(null), { passive: true });
      window.addEventListener('keydown', e => {
        if (e.key === 'Escape') closeAllMenus(null);
      });
      window.addEventListener('resize', () => closeAllMenus(null));
    }

    const vl = document.querySelector('#view-list');
    const vg = document.querySelector('#view-grid');
    if (vl) vl.onclick = () => { state.grid = false; localStorage.setItem('rd_view', 'list'); render(); };
    if (vg) vg.onclick = () => { state.grid = true; localStorage.setItem('rd_view', 'grid'); render(); };

    const et = document.querySelector('#empty-trash-btn');
    if (et) et.onclick = async () => {
      const ok = await confirmModal(t('trash'), t('emptyTrashConfirm'), t('emptyTrash'), true);
      if (!ok) return;
      try {
        await api('/api/trash/empty', { method: 'POST' });
        await goNav('trash');
        render();
        toast(t('purged'), 'success');
      } catch (err) { toast(err.message, 'error'); }
    };

    const fType = document.querySelector('#f-type');
    const fExt = document.querySelector('#f-ext');
    const fMin = document.querySelector('#f-min');
    const fMax = document.querySelector('#f-max');
    const fContent = document.querySelector('#f-content');
    const fReset = document.querySelector('#f-reset');
    const applyFilter = () => {
      state.filters.type = fType ? fType.value : '';
      state.filters.ext = fExt ? fExt.value.trim() : '';
      state.filters.min = fMin ? fMin.value.trim() : '';
      state.filters.max = fMax ? fMax.value.trim() : '';
      state.filters.content = fContent ? fContent.checked : false;
      if (state.search !== null) onSearch(state.search);
      else render();
    };
    if (fType) fType.onchange = applyFilter;
    if (fExt) fExt.oninput = () => { clearTimeout(window.__fTimer); window.__fTimer = setTimeout(applyFilter, 350); };
    if (fMin) fMin.onchange = applyFilter;
    if (fMax) fMax.onchange = applyFilter;
    if (fContent) fContent.onchange = applyFilter;
    if (fReset) fReset.onclick = () => {
      state.filters = { type: '', ext: '', min: '', max: '', sort: 'updated', order: 'desc', content: false };
      if (state.search !== null) onSearch(state.search); else render();
    };

    $('#main').onclick = async e => {
      const retrySharesBtn = e.target.closest('#retry-shares');
      if (retrySharesBtn) { e.stopPropagation(); await loadShares(); return; }

      const menuBtn = e.target.closest('.row-menu-btn');
      if (menuBtn) {
        e.stopPropagation();
        const id = menuBtn.dataset.menu;
        const panel = document.querySelector(`[data-menu-panel="${id}"]`);
        if (!panel) return;
        if (!panel.classList.contains('open')) openDropdown(panel, menuBtn);
        else closeAllMenus(null);
        return;
      }

      const copyShareBtn = e.target.closest('[data-action="copy-share"]');
      if (copyShareBtn) {
        e.stopPropagation();
        closeAllMenus(null);
        await copyShareLink(copyShareBtn.dataset.token);
        return;
      }

      const revokeShareBtn = e.target.closest('[data-action="revoke-share"]');
      if (revokeShareBtn) {
        e.stopPropagation();
        closeAllMenus(null);
        const ok = await confirmModal(t('revokeTitle'), t('revokeConfirm'), t('revoke'), true);
        if (!ok) return;
        try {
          await api('/api/shares/' + revokeShareBtn.dataset.token, { method: 'DELETE' });
          await loadShares();
          toast(t('revoked'), 'success');
        } catch (err) { toast(err.message, 'error'); }
        return;
      }

      const actionBtn = e.target.closest('[data-action]');
      if (actionBtn) {
        e.stopPropagation();
        const id = Number(actionBtn.dataset.id);
        const action = actionBtn.dataset.action;
        document.querySelectorAll('.row-menu.open').forEach(m => m.classList.remove('open'));
        if (action === 'open') {
          const node = state.items.find(n => n.id === id);
          if (node && node.kind === 'folder') {
            try { await navigateTo({ view: 'files', folder: id, name: node.name }); } catch (err) { toast(err.message, 'error'); }
          } else if (node) {
            openFileViewer(node);
          }
          return;
        }
        if (action === 'download') {
          window.location.href = `/api/nodes/${id}/download`;
        } else if (action === 'rename') await onRename(id);
        else if (action === 'move') await onMove(id);
        else if (action === 'copy') await onCopy(id);
        else if (action === 'delete') await onDelete(id);
        else if (action === 'share') await onShare(id);
        return;
      }

      const favBtn = e.target.closest('[data-fav]');
      if (favBtn) {
        e.stopPropagation();
        await toggleFavById(Number(favBtn.dataset.fav));
        return;
      }

      const infoBtn = e.target.closest('[data-info]');
      if (infoBtn) {
        e.stopPropagation();
        openInfoPanel(Number(infoBtn.dataset.info));
        return;
      }

      const infoAct = e.target.closest('[data-info-act]');
      if (infoAct) {
        e.stopPropagation();
        const act = infoAct.dataset.infoAct;
        const id = Number(infoAct.dataset.id || 0);
        if (act === 'close') { closeInfoPanel(); return; }
        if (act === 'fav') { await toggleFavById(id); openInfoPanel(id); return; }
        if (act === 'download') { window.location.href = `/api/nodes/${id}/download`; return; }
        if (act === 'rename') { await onRename(id); closeInfoPanel(); return; }
        if (act === 'share') { await onShare(id); return; }
        if (act === 'versions') {
          const node = state.items.find(n => n.id === id);
          if (node) openVersions(node);
          return;
        }
        if (act === 'copy') { await onCopy(id); closeInfoPanel(); return; }
        if (act === 'delete') { await onDelete(id); closeInfoPanel(); return; }
        return;
      }

      const trashBtn = e.target.closest('[data-trash]');
      if (trashBtn) {
        e.stopPropagation();
        const id = Number(trashBtn.dataset.id);
        const act = trashBtn.dataset.trash;
        if (act === 'restore') {
          try {
            await api(`/api/nodes/${id}/restore`, { method: 'POST' });
            await goNav('trash');
            render();
            toast(t('restored'), 'success');
          } catch (err) { toast(err.message, 'error'); }
          return;
        }
        if (act === 'purge') {
          const ok = await confirmModal(t('trash'), t('purgeConfirm'), t('purge'), true);
          if (!ok) return;
          try {
            await api(`/api/nodes/${id}/purge`, { method: 'POST' });
            await goNav('trash');
            render();
            toast(t('purged'), 'success');
          } catch (err) { toast(err.message, 'error'); }
          return;
        }
        return;
      }

      if (state.view === 'trash') return;

      const card = e.target.closest('.grid-card');
      if (card) {
        const id = Number(card.dataset.id);
        const kind = card.dataset.kind;
        if (kind === 'folder' && state.search === null) {
          const node = state.items.find(n => n.id === id);
          try { await navigateTo({ view: 'files', folder: id, name: node ? node.name : '' }); } catch (err) { toast(err.message, 'error'); }
        } else if (kind === 'file') {
          const node = state.items.find(n => n.id === id);
          if (node) openFileViewer(node);
        }
        return;
      }

      const row = e.target.closest('.file-row');
      if (row && row.dataset.kind === 'folder' && state.search === null) {
        const id = Number(row.dataset.id);
        const node = state.items.find(n => n.id === id);
        try {
          await navigateTo({ view: 'files', folder: id, name: node ? node.name : '' });
        } catch (err) { toast(err.message, 'error'); }
        return;
      }
      if (row && row.dataset.kind === 'file') {
        const id = Number(row.dataset.id);
        const node = state.items.find(n => n.id === id);
        if (node) { openFileViewer(node); }
        return;
      }

      const crumb = e.target.closest('[data-crumb]');
      if (crumb) {
        const id = crumb.dataset.crumb === '' ? null : Number(crumb.dataset.crumb);
        const idx = state.path.findIndex(q => q.id === id);
        const nm = idx >= 0 ? state.path[idx].name : '';
        try {
          await navigateTo({ view: 'files', folder: id, name: nm });
        } catch (err) { toast(err.message, 'error'); }
      }

    };

    // The info panel lives outside #main; delegate its action buttons here too.
    const ip = document.querySelector('#info-panel');
    if (ip) {
      ip.onclick = async e => {
        const infoAct = e.target.closest('[data-info-act]');
        if (!infoAct) return;
        const act = infoAct.dataset.infoAct;
        const id = Number(infoAct.dataset.id || 0);
        if (act === 'close') { closeInfoPanel(); return; }
        if (act === 'fav') { await toggleFavById(id); openInfoPanel(id); return; }
        if (act === 'download') { window.location.href = `/api/nodes/${id}/download`; return; }
        if (act === 'rename') { await onRename(id); closeInfoPanel(); return; }
        if (act === 'share') { await onShare(id); return; }
        if (act === 'versions') {
          const node = state.items.find(n => n.id === id);
          if (node) openVersions(node);
          return;
        }
        if (act === 'copy') { await onCopy(id); closeInfoPanel(); return; }
        if (act === 'delete') { await onDelete(id); closeInfoPanel(); return; }
      };
    }
  }

  /* Row and toolbar actions: rename, move, copy, delete and share. */
  async function onSearch(q) {
    const term = q.trim();
    if (!term) {
      if (state.search !== null) {
        state.search = null;
        try {
          if (state.view !== 'files') { await goNav('files'); }
          else { await loadBrowse(state.folder); render(); }
        } catch (_) {}
      }
      return;
    }
    const f = state.filters;
    const params = new URLSearchParams({ q: term });
    if (f.type) params.set('type', f.type);
    if (f.ext) params.set('ext', f.ext.replace(/^\./, ''));
    if (f.min) params.set('min_size', f.min);
    if (f.max) params.set('max_size', f.max);
    if (f.content) params.set('in_content', 'true');
    params.set('sort', f.sort || 'updated');
    params.set('order', f.order || 'desc');
    try {
      const data = await api('/api/search?' + params.toString());
      state.search = term;
      state.items = data.items || [];
      render();
    } catch (err) { toast(err.message, 'error'); }
  }

  async function toggleFavById(id) {
    const node = state.items.find(n => n.id === id);
    if (!node) return;
    try {
      if (node.favorite) {
        await api(`/api/nodes/${id}/favorite`, { method: 'DELETE' });
        node.favorite = false;
      } else {
        await api(`/api/nodes/${id}/favorite`, { method: 'POST' });
        node.favorite = true;
      }
      toast(node.favorite ? t('fav') : t('unfav'), 'success');
      if (state.view === 'favorites' && !node.favorite) {
        await goNav('favorites');
        render();
      } else {
        render();
      }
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
    if (state.folder) fd.append('parent_id', state.folder);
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
        <div class="field"><select id="move-select" style="width:100%;padding:10px 12px;box-shadow:var(--border-s);border-radius:var(--radius);background:var(--surface);outline:none;font-size:14px;color:var(--text)">${options}</select></div>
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
        <div class="field">
          <label>${esc(t('sharePassword'))}</label>
          <input id="share-password" type="password" maxlength="64" autocomplete="new-password">
        </div>
        <label class="chk" style="display:inline-flex;align-items:center;gap:6px;font-size:14px;color:var(--text-dim);margin-bottom:14px"><input type="checkbox" id="share-dl" checked style="accent-color:var(--accent)"> ${esc(t('allowDownload'))}</label>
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
      const pwVal = ov.querySelector('#share-password').value;
      if (pwVal) body.password = pwVal;
      body.allow_download = ov.querySelector('#share-dl').checked;
      try {
        const data = await api(`/api/nodes/${id}/share`, { method: 'POST', json: body });
        const url = data.share.url;
        const abs = new URL(url, window.location.origin).href;
        const prot = data.share.has_password ? `<div style="font-size:12.5px;color:var(--text-dim);margin-bottom:6px;display:flex;align-items:center;gap:6px">${svg('key')} ${esc(t('sharePassword'))}</div>` : '';
        ov.querySelector('#share-result-box').innerHTML = `
          <div class="share-result">
            ${prot}
            <input readonly value="${esc(abs)}">
            <button class="btn btn-ghost" style="padding:6px 12px" id="copy-share">${esc(t('copyLink'))}</button>
          </div>`;
        ov.querySelector('#copy-share').onclick = () => copyShareLink(data.share.token);
        toast(t('linkCreated'), 'success');
      } catch (err) { toast(err.message, 'error'); }
    };
  }

    /* Profile and account settings. */

  function pwField(name, label, autocomplete) {
    return `
      <div class="field">
        <label for="pw-${name}">${esc(label)}</label>
        <div class="pw-wrap">
          <input id="pw-${name}" type="password" autocomplete="${autocomplete}" maxlength="128">
          <button type="button" class="icon-btn pw-toggle" data-for="${name}" title="${esc(t('showPassword'))}">${svg('eye')}</button>
        </div>
      </div>`;
  }

  function bindPwToggles(root) {
    root.querySelectorAll('.pw-toggle').forEach(btn => {
      btn.onclick = () => {
        const input = root.querySelector('#pw-' + btn.dataset.for);
        if (!input) return;
        const show = input.type === 'password';
        input.type = show ? 'text' : 'password';
        btn.title = t(show ? 'hidePassword' : 'showPassword');
        btn.innerHTML = svg(show ? 'eyeOff' : 'eye');
      };
    });
  }

  function openProfileModal() {
    const u = state.user;
    const ov = openModal(`
      <div class="modal modal-profile">
        <h2>${esc(t('profileTitle'))}</h2>
        <div class="profile-head">
          <div class="profile-avatar">${avatarMark(72)}</div>
          <div>
            <div class="profile-name">${esc(u.username)}</div>
            <div class="profile-email">${esc(u.email)}</div>
          </div>
        </div>
        <button class="btn btn-ghost btn-block" id="change-photo-btn">${svg('upload')} ${esc(t('changePhoto'))}</button>
        <div class="profile-info">
          <div class="info-row"><span>${esc(t('usernameInfo'))}</span><strong>${esc(u.username)}</strong></div>
          <div class="info-row"><span>${esc(t('emailInfo'))}</span><strong>${esc(u.email)}</strong></div>
          <div class="info-row"><span>${esc(t('memberSince'))}</span><strong>${esc(formatDate(u.created_at))}</strong></div>
        </div>
        <div class="modal-actions">
          <button class="btn btn-primary" data-close>${esc(t('close'))}</button>
        </div>
        <input type="file" id="avatar-file-input" accept="image/jpeg,image/png,image/webp" hidden>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
    ov.querySelector('#change-photo-btn').onclick = () => ov.querySelector('#avatar-file-input').click();
    ov.querySelector('#avatar-file-input').onchange = e => {
      const f = e.target.files && e.target.files[0];
      if (!f) return;
      e.target.value = '';
      openCropper(f);
    };
  }

  function openCropper(file) {
    const mimeOk = ['image/jpeg', 'image/png', 'image/webp'].includes(file.type);
    if (!mimeOk) { toast(t('unsupportedType'), 'error'); return; }
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      const ov = openModal(`
        <div class="modal modal-crop">
          <h2>${esc(t('cropTitle'))}</h2>
          <p class="crop-hint">${esc(t('cropHint'))}</p>
          <div class="crop-stage"><div class="crop-viewport" id="crop-viewport"><img id="crop-img" src="${url}" alt=""></div></div>
          <div class="crop-tools">
            <button type="button" class="icon-btn" id="crop-zoom-out" title="${esc(t('zoomOut'))}">${svg('zoomOut')}</button>
            <input type="range" id="crop-zoom" min="0" max="1" step="0.001" value="1">
            <button type="button" class="icon-btn" id="crop-zoom-in" title="${esc(t('zoomIn'))}">${svg('zoomIn')}</button>
          </div>
          <div class="modal-actions">
            <button class="btn btn-ghost" data-close>${esc(t('cropCancel'))}</button>
            <button class="btn btn-primary" id="crop-done">${esc(t('cropDone'))}</button>
          </div>
        </div>`);
      const vp = ov.querySelector('#crop-viewport');
      const cImg = ov.querySelector('#crop-img');
      const winW = window.innerWidth;
      const winH = window.innerHeight;
      const vpSize = Math.max(180, Math.min(360, winW - 56, winH - 320));
      vp.style.width = vpSize + 'px';
      vp.style.height = vpSize + 'px';

      let scale, tx, ty;
      const baseW = img.naturalWidth, baseH = img.naturalHeight;
      const cover = Math.max(vpSize / baseW, vpSize / baseH);
      const minScale = cover;
      const maxScale = Math.max(4, cover * 3);
      scale = cover;
      tx = (vpSize - baseW * scale) / 2;
      ty = (vpSize - baseH * scale) / 2;

      cImg.style.width = baseW + 'px';
      cImg.style.height = baseH + 'px';
      cImg.style.transformOrigin = '0 0';

      function clamp() {
        const minX = vpSize - baseW * scale;
        const minY = vpSize - baseH * scale;
        tx = Math.min(0, Math.max(minX, tx));
        ty = Math.min(0, Math.max(minY, ty));
      }
      function syncSlider() {
        ov.querySelector('#crop-zoom').value = ((scale - minScale) / (maxScale - minScale)).toFixed(3);
      }
      function applyTransform() {
        cImg.style.transform = `translate(${tx}px, ${ty}px) scale(${scale})`;
        syncSlider();
      }
      function setZoom(ns, px, py) {
        ns = Math.min(maxScale, Math.max(minScale, ns));
        const rect = vp.getBoundingClientRect();
        const cx = (px == null ? rect.left + rect.width / 2 : px) - rect.left;
        const cy = (py == null ? rect.top + rect.height / 2 : py) - rect.top;
        const ix = (cx - tx) / scale;
        const iy = (cy - ty) / scale;
        scale = ns;
        tx = cx - ix * scale;
        ty = cy - iy * scale;
        clamp();
        applyTransform();
      }
      applyTransform();

      let dragging = false, sx = 0, sy = 0, stx = 0, sty = 0;
      function onMove(e) {
        if (!dragging) return;
        tx = stx + (e.clientX - sx);
        ty = sty + (e.clientY - sy);
        clamp();
        applyTransform();
      }
      function onUp() {
        dragging = false;
        vp.style.cursor = 'grab';
      }
      vp.addEventListener('mousedown', e => {
        dragging = true; sx = e.clientX; sy = e.clientY; stx = tx; sty = ty;
        vp.style.cursor = 'grabbing';
      });
      window.addEventListener('mousemove', onMove);
      window.addEventListener('mouseup', onUp);

      const touches = new Map();
      vp.addEventListener('touchstart', e => {
        e.preventDefault();
        for (const t of e.changedTouches) touches.set(t.identifier, { x: t.clientX, y: t.clientY });
      }, { passive: false });
      vp.addEventListener('touchmove', e => {
        e.preventDefault();
        if (touches.size <= 1 && e.touches.length === 1) {
          const t = e.touches[0];
          const prev = touches.get(t.identifier);
          if (prev) {
            tx += t.clientX - prev.x;
            ty += t.clientY - prev.y;
            clamp();
            applyTransform();
            touches.set(t.identifier, { x: t.clientX, y: t.clientY });
          }
        } else if (e.touches.length >= 2) {
          const arr = [...e.touches];
          const p0 = touches.get(arr[0].identifier);
          const p1 = touches.get(arr[1].identifier);
          if (p0 && p1) {
            const d0 = Math.hypot(p1.x - p0.x, p1.y - p0.y);
            const d1 = Math.hypot(arr[1].clientX - arr[0].clientX, arr[1].clientY - arr[0].clientY);
            if (d0 > 0) {
              const cx = (arr[0].clientX + arr[1].clientX) / 2;
              const cy = (arr[0].clientY + arr[1].clientY) / 2;
              setZoom(scale * (d1 / d0), cx, cy);
            }
          }
          for (const t of e.changedTouches) touches.set(t.identifier, { x: t.clientX, y: t.clientY });
        }
      }, { passive: false });
      vp.addEventListener('touchend', e => {
        for (const t of e.changedTouches) touches.delete(t.identifier);
      });

      vp.addEventListener('wheel', e => {
        e.preventDefault();
        setZoom(scale * (e.deltaY < 0 ? 1.1 : 0.9), e.clientX, e.clientY);
      }, { passive: false });

      ov.querySelector('#crop-zoom-in').onclick = () => setZoom(scale * 1.15);
      ov.querySelector('#crop-zoom-out').onclick = () => setZoom(scale / 1.15);
      ov.querySelector('#crop-zoom').oninput = e => {
        const v = parseFloat(e.target.value);
        setZoom(minScale + v * (maxScale - minScale));
      };

      const cleanup = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        URL.revokeObjectURL(url);
      };
      ov.querySelector('[data-close]').onclick = () => { cleanup(); closeModal(); };

      ov.querySelector('#crop-done').onclick = async () => {
        const size = 512;
        const cv = document.createElement('canvas');
        cv.width = size; cv.height = size;
        const ctx = cv.getContext('2d');
        const sx0 = -tx / scale;
        const sy0 = -ty / scale;
        const sw = vpSize / scale;
        const sh = vpSize / scale;
        ctx.drawImage(img, sx0, sy0, sw, sh, 0, 0, size, size);
        let blob = null;
        try { blob = await new Promise(r => cv.toBlob(r, 'image/webp', 0.85)); } catch (_) {}
        cleanup();
        closeModal();
        if (!blob) { toast(t('badImage'), 'error'); return; }
        await uploadAvatar(blob);
      };
    };
    img.onerror = () => { URL.revokeObjectURL(url); toast(t('badImage'), 'error'); };
    img.src = url;
  }

  async function uploadAvatar(blob) {
    const fd = new FormData();
    fd.append('file', blob, 'avatar.webp');
    try {
      const csrf = getCookie('csrf');
      const headers = {};
      if (csrf) headers['X-CSRF-Token'] = csrf;
      const res = await fetch('/api/me/avatar', { method: 'POST', body: fd, headers, credentials: 'same-origin' });
      const data = await res.json().catch(() => null);
      if (!res.ok) throw new Error(data && data.error ? data.error : t('errors.generic'));
      state.user = data.user;
      state.avatarBust = (state.avatarBust || 0) + 1;
      render();
      toast(t('avatarUpdated'), 'success');
    } catch (err) {
      toast(err.message, 'error');
    }
  }

  function openSettingsModal() {
    const ov = openModal(`
      <div class="modal modal-settings">
        <h2>${esc(t('settingsTitle'))}</h2>

        <div class="settings-section">
          <h3>${esc(t('passwordSection'))}</h3>
          <form id="password-form" autocomplete="off">
            ${pwField('current', t('currentPassword'), 'current-password')}
            ${pwField('new', t('newPassword'), 'new-password')}
            ${pwField('confirm', t('confirmPassword'), 'new-password')}
            <p class="hint">${esc(t('passwordHint'))}</p>
            <div class="form-error" id="pw-error"></div>
            <button class="btn btn-primary" type="submit">${esc(t('saveChanges'))}</button>
          </form>
        </div>

        <div class="settings-section">
          <h3>${esc(t('usernameSection'))}</h3>
          <div class="field-row">
            <input id="settings-username" maxlength="32" autocapitalize="none" spellcheck="false" value="${esc(state.user.username)}">
            <button class="btn btn-primary" id="save-username">${esc(t('saveChanges'))}</button>
          </div>
          <div class="form-error" id="username-error"></div>
        </div>

        <div class="settings-section">
          <h3>${esc(t('emailSection'))}</h3>
          <div class="field-row">
            <input id="settings-email" type="email" maxlength="255" autocapitalize="none" spellcheck="false" value="${esc(state.user.email)}">
            <button class="btn btn-primary" id="save-email">${esc(t('saveChanges'))}</button>
          </div>
          <div class="form-error" id="email-error"></div>
        </div>

        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
        </div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
    bindPwToggles(ov);

    ov.querySelector('#password-form').onsubmit = async e => {
      e.preventDefault();
      const errEl = ov.querySelector('#pw-error');
      errEl.textContent = '';
      const cur = ov.querySelector('#pw-current').value;
      const nw = ov.querySelector('#pw-new').value;
      const cf = ov.querySelector('#pw-confirm').value;
      if (!cur || !nw || !cf) { errEl.textContent = t('errors.invalidInput'); return; }
      if (nw.length < 8) { errEl.textContent = t('passwordHint'); return; }
      if (nw !== cf) { errEl.textContent = t('passwordMismatch'); return; }
      try {
        await api('/api/me/password', { method: 'PATCH', json: { current_password: cur, new_password: nw } });
        closeModal();
        toast(t('passwordChanged'), 'success');
      } catch (err) { errEl.textContent = err.message; }
    };

    ov.querySelector('#save-username').onclick = async () => {
      const errEl = ov.querySelector('#username-error');
      errEl.textContent = '';
      const username = ov.querySelector('#settings-username').value.trim();
      if (!username) { errEl.textContent = t('errors.invalidInput'); return; }
      try {
        const data = await api('/api/me/username', { method: 'PATCH', json: { username } });
        state.user = data.user;
        render();
        closeModal();
        toast(t('usernameUpdated'), 'success');
      } catch (err) { errEl.textContent = err.message; }
    };

    ov.querySelector('#save-email').onclick = async () => {
      const errEl = ov.querySelector('#email-error');
      errEl.textContent = '';
      const email = ov.querySelector('#settings-email').value.trim();
      if (!email || !/.+@.+/.test(email)) { errEl.textContent = t('errors.invalidInput'); return; }
      try {
        const data = await api('/api/me/email', { method: 'PATCH', json: { email } });
        state.user = data.user;
        render();
        closeModal();
        toast(t('emailUpdated'), 'success');
      } catch (err) { errEl.textContent = err.message; }
    };
  }

  function openForgotModal() {
    let resetToken = null;
    const ov = openModal(`
      <div class="modal">
        <h2>${esc(t('forgotTitle'))}</h2>
        <div id="forgot-step-email">
          <p class="auth-sub">${esc(t('forgotSub'))}</p>
          <div class="field">
            <label>${esc(t('email'))}</label>
            <input id="forgot-email" type="email" placeholder="${esc(t('forgotEmailPlaceholder'))}" maxlength="255">
          </div>
          <div class="form-error" id="forgot-error"></div>
          <div class="modal-actions">
            <button class="btn btn-ghost" data-close>${esc(t('cancelText'))}</button>
            <button class="btn btn-primary" id="forgot-submit">${esc(t('sendResetLink'))}</button>
          </div>
        </div>
        <div id="forgot-step-reset" style="display:none">
          <h3 class="reset-title">${esc(t('resetPasswordTitle'))}</h3>
          <p class="auth-sub">${esc(t('resetPasswordSub'))}</p>
          <div class="notice">${esc(t('recoveryNotImplemented'))}</div>
          ${pwField('resetnew', t('newPassword'), 'new-password')}
          ${pwField('resetconfirm', t('confirmPassword'), 'new-password')}
          <div class="form-error" id="forgot-reset-error"></div>
          <div class="modal-actions">
            <button class="btn btn-ghost" data-close>${esc(t('cancelText'))}</button>
            <button class="btn btn-primary" id="reset-submit">${esc(t('saveChanges'))}</button>
          </div>
        </div>
      </div>`);
    ov.querySelectorAll('[data-close]').forEach(b => b.onclick = closeModal);
    bindPwToggles(ov);
    ov.querySelector('#forgot-submit').onclick = async () => {
      const errEl = ov.querySelector('#forgot-error');
      errEl.textContent = '';
      const email = ov.querySelector('#forgot-email').value.trim();
      if (!email || !/.+@.+/.test(email)) { errEl.textContent = t('errors.invalidInput'); return; }
      try {
        const data = await api('/api/auth/forgot-password', { method: 'POST', json: { email } });
        if (!data.reset_token) { errEl.textContent = t('errors.generic'); return; }
        resetToken = data.reset_token;
        ov.querySelector('#forgot-step-email').style.display = 'none';
        ov.querySelector('#forgot-step-reset').style.display = 'block';
        ov.querySelector('#pw-resetnew').focus();
      } catch (err) {
        errEl.textContent = err.message;
      }
    };
    ov.querySelector('#reset-submit').onclick = async () => {
      const errEl = ov.querySelector('#forgot-reset-error');
      errEl.textContent = '';
      const p1 = ov.querySelector('#pw-resetnew').value;
      const p2 = ov.querySelector('#pw-resetconfirm').value;
      if (!p1 || p1.length < 8) { errEl.textContent = t('passwordHint'); return; }
      if (p1 !== p2) { errEl.textContent = t('passwordMismatch'); return; }
      if (!resetToken) { errEl.textContent = t('errors.generic'); return; }
      try {
        await api('/api/auth/reset-password', { method: 'POST', json: { token: resetToken, new_password: p1 } });
        closeModal();
        toast(t('passwordChanged'), 'success');
      } catch (err) {
        errEl.textContent = err.message;
      }
    };
  }
  /* File viewer and built-in code editor. */

  const CODE_MODES = {
    js: 'javascript', mjs: 'javascript', cjs: 'javascript', jsx: 'javascript',
    ts: 'javascript', tsx: 'javascript',
    rs: 'rust', py: 'python', java: 'clike', c: 'clike', h: 'clike',
    cpp: 'clike', cc: 'clike', cxx: 'clike', hpp: 'clike', cs: 'text/x-csharp',
    go: 'go', php: 'php', rb: 'ruby', kt: 'text/x-kotlin',
    swift: 'swift', dart: 'dart', lua: 'lua',
    sh: 'shell', bash: 'shell', zsh: 'shell', sql: 'sql',
    html: 'htmlmixed', htm: 'htmlmixed', vue: 'htmlmixed',
    css: 'css', scss: 'sass', sass: 'sass', less: 'css',
    json: 'application/json', xml: 'xml',
    yml: 'yaml', yaml: 'yaml', md: 'markdown', markdown: 'markdown',
    toml: 'toml', ini: 'properties', env: 'shell', properties: 'properties',
    conf: 'nginx', nginx: 'nginx', cfg: 'properties'
  };

  function langForName(name) {
    const lower = String(name || '').toLowerCase();
    if (lower === 'dockerfile') return 'dockerfile';
    const ext = lower.split('.').pop() || '';
    return CODE_MODES[ext] || null;
  }

  const TEXT_EXTS = new Set([
    'txt', 'text', 'log', 'md', 'markdown', 'json', 'js', 'mjs', 'cjs', 'jsx',
    'ts', 'tsx', 'rs', 'py', 'java', 'c', 'h', 'cpp', 'cc', 'cxx', 'hpp', 'cs',
    'go', 'php', 'rb', 'kt', 'kts', 'swift', 'dart', 'lua', 'sh', 'bash', 'zsh',
    'sql', 'html', 'htm', 'vue', 'css', 'scss', 'sass', 'less', 'xml', 'yml',
    'yaml', 'toml', 'ini', 'env', 'properties', 'conf', 'nginx', 'cfg',
    'dockerfile', 'gitignore', 'dockerignore', 'lock', 'sample', 'example',
    'csv', 'tsv', 'svg'
  ]);

  function classifyNode(node) {
    const ext = (node.name.split('.').pop() || '').toLowerCase();
    const mime = (node.mime_type || '').toLowerCase();
    if (mime.startsWith('image/') || ['jpg','jpeg','png','gif','webp','svg','bmp','ico','avif'].includes(ext)) return 'image';
    if (ext === 'pdf' || mime === 'application/pdf') return 'pdf';
    if (mime.startsWith('video/') || ['mp4','webm','ogv','mov','m4v'].includes(ext)) return 'video';
    if (mime.startsWith('audio/') || ['mp3','wav','oga','m4a','flac','opus','aac'].includes(ext)) return 'audio';
    if (['zip','rar','7z','tar','gz','bz2','xz'].includes(ext)) return 'archive';
    if (TEXT_EXTS.has(ext) || mime.startsWith('text/') || mime === 'application/json') return 'text';
    return 'text';
  }

  function openFileViewer(node) {
    const kind = classifyNode(node);
    if (kind === 'image') return openImageViewer(node);
    if (kind === 'pdf') return openPdfViewer(node);
    if (kind === 'video') return openMediaViewer(node, 'video');
    if (kind === 'audio') return openMediaViewer(node, 'audio');
    if (kind === 'archive') return openInfoViewer(node, 'archive');
    return openEditor(node);
  }

  function openImageViewer(node) {
    const ov = openModal(`
      <div class="modal modal-preview">
        <h2>${esc(node.name)}</h2>
        <div class="preview-body"><img class="preview-img" src="/api/nodes/${node.id}/media" alt="${esc(node.name)}"></div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
          <a class="btn btn-primary" href="/api/nodes/${node.id}/download">${svg('download')} ${esc(t('download'))}</a>
        </div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
  }

  function openPdfViewer(node) {
    const ov = openModal(`
      <div class="modal modal-preview">
        <h2>${esc(node.name)}</h2>
        <div class="preview-body"><iframe class="preview-frame" src="/api/nodes/${node.id}/media"></iframe></div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
          <a class="btn btn-primary" href="/api/nodes/${node.id}/download">${svg('download')} ${esc(t('download'))}</a>
        </div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
  }

  function openMediaViewer(node, kind) {
    const ov = openModal(`
      <div class="modal modal-preview">
        <h2>${esc(node.name)}</h2>
        <div class="preview-body">${kind === 'video' ? `<video class="preview-media" src="/api/nodes/${node.id}/media" controls playsinline></video>` : `<audio class="preview-audio" src="/api/nodes/${node.id}/media" controls></audio>`}</div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
          <a class="btn btn-primary" href="/api/nodes/${node.id}/download">${svg('download')} ${esc(t('download'))}</a>
        </div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
  }

  function openInfoViewer(node, kind) {
    const ov = openModal(`
      <div class="modal">
        <h2>${esc(node.name)}</h2>
        <div class="info-file">${kind === 'archive' ? svg('archive') : svg('file')}</div>
        <div class="profile-info">
          <div class="info-row"><span>${esc(t('type'))}</span><strong>${esc(node.mime_type || t('unknown'))}</strong></div>
          <div class="info-row"><span>${esc(t('size'))}</span><strong>${esc(formatBytes(node.size_bytes))}</strong></div>
        </div>
        <div class="modal-actions">
          <button class="btn btn-ghost" data-close>${esc(t('close'))}</button>
          <a class="btn btn-primary" href="/api/nodes/${node.id}/download">${svg('download')} ${esc(t('download'))}</a>
        </div>
      </div>`);
    ov.querySelector('[data-close]').onclick = closeModal;
  }

  let cmLoading = null;
  function loadCodemirror() {
    if (window.CodeMirror) return Promise.resolve();
    if (cmLoading) return cmLoading;
    cmLoading = new Promise((resolve, reject) => {
      const l = document.createElement('link');
      l.rel = 'stylesheet';
      l.href = '/static/vendor/cm/codemirror.bundle.css?v=2';
      const s = document.createElement('script');
      s.src = '/static/vendor/cm/codemirror.bundle.js?v=2';
      s.onload = () => resolve();
      s.onerror = () => reject(new Error(t('saveFailed')));
      document.head.appendChild(l);
      document.head.appendChild(s);
    });
    return cmLoading;
  }

  const wordHint = (cm) => {
    const cur = cm.getCursor();
    const start = cm.findWordAt(cur);
    const word = cm.getRange(start.start, start.end) || '';
    const words = new Set();
    const re = /[A-Za-z_][A-Za-z0-9_]*/g;
    for (let i = 0; i < cm.lineCount(); i++) {
      const line = cm.getLine(i);
      let m;
      while ((m = re.exec(line))) words.add(m[0]);
    }
    if (word && !words.has(word)) words.add(word);
    const list = Array.from(words).filter(w => w !== word).sort().slice(0, 40);
    return { list, from: start.start, to: start.end };
  };

  async function openEditor(node) {
    if ((node.size_bytes || 0) > 2 * 1024 * 1024) { toast(t('editorTooLarge'), 'error'); return; }
    try { await loadCodemirror(); }
    catch (err) { toast(err.message || t('editorTitle'), 'error'); return; }

    let data;
    try {
      data = await api(`/api/nodes/${node.id}/content`);
    } catch (err) {
      if (err.status === 413) toast(t('editorTooLarge'), 'error');
      else if (err.status === 400) openInfoViewer(node, 'binary');
      else toast(err.message, 'error');
      return;
    }

    const lang = langForName(node.name);
    const ov = document.createElement('div');
    ov.className = 'editor-overlay';
    ov.innerHTML = `
      <div class="editor-bar">
        <div class="editor-file" id="editor-file"><span class="editor-dot"></span><strong>${esc(node.name)}</strong><span class="editor-lang">${esc(lang || 'text')}</span></div>
        <div class="editor-status" id="editor-status">${esc(t('saved'))}</div>
        <div class="editor-tools">
          <button class="btn btn-primary" id="editor-save">${svg('save')} ${esc(t('save'))}</button>
          <button class="icon-btn" id="editor-undo" title="${esc(t('undo'))}">${svg('undo')}</button>
          <button class="icon-btn" id="editor-redo" title="${esc(t('redo'))}">${svg('redo')}</button>
          <button class="icon-btn" id="editor-find" title="${esc(t('find'))}">${svg('search')}</button>
          <button class="icon-btn" id="editor-wrap" title="${esc(t('wordWrap'))}">${svg('wrapText')}</button>
          <button class="icon-btn" id="editor-font-down" title="${esc(t('zoomOut'))}">${svg('zoomOut')}</button>
          <button class="icon-btn" id="editor-font-up" title="${esc(t('zoomIn'))}">${svg('zoomIn')}</button>
          <a class="icon-btn" href="/api/nodes/${node.id}/download" title="${esc(t('download'))}">${svg('download')}</a>
          <button class="icon-btn" id="editor-close" title="${esc(t('close'))}">${svg('x')}</button>
        </div>
      </div>
      <div class="editor-body"><textarea id="editor-ta"></textarea></div>`;
    document.body.appendChild(ov);

    const ta = ov.querySelector('#editor-ta');
    const statusEl = ov.querySelector('#editor-status');
    const fileEl = ov.querySelector('#editor-file');
    let cm = null;
    let dirty = false;
    let baseSha = data.sha256 || null;
    let closed = false;
    let initLoad = true;

    function setStatus(txt, kind) {
      statusEl.textContent = txt;
      statusEl.dataset.kind = kind || '';
    }
    function markDirty(v) {
      dirty = v;
      fileEl.classList.toggle('dirty', v);
      setStatus(v ? t('unsaved') : t('saved'), v ? 'warn' : '');
    }

    try {
      cm = CodeMirror.fromTextArea(ta, {
        mode: lang || null,
        lineNumbers: true,
        styleActiveLine: true,
        autoCloseBrackets: true,
        matchBrackets: true,
        indentUnit: 2,
        tabSize: 2,
        indentWithTabs: false,
        lineWrapping: false,
        spellcheck: false,
        viewportMargin: Infinity,
        foldGutter: true,
        gutters: ['CodeMirror-linenumbers', 'CodeMirror-foldgutter'],
        extraKeys: {
          'Ctrl-S': () => doSave(),
          'Cmd-S': () => doSave(),
          'Ctrl-H': () => cm.execCommand('replace'),
          'Cmd-H': () => cm.execCommand('replace'),
          'Ctrl-Space': () => CodeMirror.showHint(cm, wordHint)
        }
      });
      cm.on('change', () => { if (!initLoad && !dirty) markDirty(true); });
      cm.setValue(data.content);
      initLoad = false;
      cm.clearHistory();
      cm.refresh();
    } catch (err) {
      ov.remove();
      toast(err.message, 'error');
      return;
    }

    async function doSave() {
      if (!dirty) { setStatus(t('saved')); return; }
      setStatus(t('saving'), 'busy');
      try {
        const res = await api(`/api/nodes/${node.id}/content`, { method: 'PUT', json: { content: cm.getValue(), base_sha256: baseSha } });
        baseSha = res.sha256 || baseSha;
        markDirty(false);
        setStatus(t('saved'));
      } catch (err) {
        if (err.status === 409) await askConflict();
        else { setStatus(t('saveFailed'), 'error'); toast(err.message, 'error'); }
      }
    }

    async function askConflict() {
      const choice = await new Promise(resolve => {
        const ovc = openModal(`
          <div class="modal">
            <h2>${esc(t('fileChanged'))}</h2>
            <div class="modal-actions">
              <button class="btn btn-ghost" id="conflict-keep">${esc(t('keepEditing'))}</button>
              <button class="btn btn-ghost" id="conflict-reload">${esc(t('reloadFile'))}</button>
              <button class="btn btn-danger" id="conflict-overwrite">${esc(t('overwriteFile'))}</button>
            </div>
          </div>`);
        ovc.querySelector('#conflict-keep').onclick = () => { closeModal(); resolve('keep'); };
        ovc.querySelector('#conflict-reload').onclick = () => { closeModal(); resolve('reload'); };
        ovc.querySelector('#conflict-overwrite').onclick = () => { closeModal(); resolve('overwrite'); };
      });
      if (choice === 'keep') return;
      if (choice === 'reload') {
        try {
          const fresh = await api(`/api/nodes/${node.id}/content`);
          cm.setValue(fresh.content);
          baseSha = fresh.sha256;
          cm.clearHistory();
          markDirty(false);
        } catch (e) { toast(e.message, 'error'); }
        return;
      }
      if (choice === 'overwrite') {
        try {
          const res = await api(`/api/nodes/${node.id}/content`, { method: 'PUT', json: { content: cm.getValue() } });
          baseSha = res.sha256 || baseSha;
          markDirty(false);
        } catch (e) { setStatus(t('saveFailed'), 'error'); toast(e.message, 'error'); }
      }
    }

    function cleanup() {
      if (closed) return;
      closed = true;
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('beforeunload', onBeforeUnload);
      ov.remove();
    }
    function onBeforeUnload(e) {
      if (dirty) { e.preventDefault(); e.returnValue = ''; }
    }
    function onKey(e) {
      if (e.key === 'Escape' && !document.querySelector('.CodeMirror-dialog')) {
        e.stopPropagation();
        askBeforeClose();
      }
    }
    function askBeforeClose() {
      if (!dirty) { cleanup(); return; }
      confirmModal(t('closeUnsaved'), '', t('discard'), true).then(ok => { if (ok) cleanup(); });
    }
    window.addEventListener('beforeunload', onBeforeUnload);
    window.addEventListener('keydown', onKey);

    ov.querySelector('#editor-save').onclick = doSave;
    ov.querySelector('#editor-undo').onclick = () => cm.undo();
    ov.querySelector('#editor-redo').onclick = () => cm.redo();
    ov.querySelector('#editor-find').onclick = () => cm.execCommand('find');
    ov.querySelector('#editor-wrap').onclick = () => {
      const w = !cm.getOption('lineWrapping');
      cm.setOption('lineWrapping', w);
      ov.querySelector('#editor-wrap').classList.toggle('active', w);
    };
    const fontSize = { v: 14 };
    function applyFont() { ov.querySelector('.CodeMirror').style.fontSize = fontSize.v + 'px'; }
    ov.querySelector('#editor-font-up').onclick = () => { fontSize.v = Math.min(24, fontSize.v + 1); applyFont(); };
    ov.querySelector('#editor-font-down').onclick = () => { fontSize.v = Math.max(10, fontSize.v - 1); applyFont(); };
    ov.querySelector('#editor-close').onclick = askBeforeClose;
    setTimeout(() => { cm.refresh(); cm.focus(); }, 30);
  }

  init().catch(() => render());
})();
