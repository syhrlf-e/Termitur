# PRD — Termitur v1.0.0
> **"Your terminal, now structured."**

---

## 1. Overview

**Termitur** adalah aplikasi terminal terstruktur berbasis TUI (Terminal User Interface) yang dirancang untuk developer enthusiast yang sering bekerja dengan banyak terminal sekaligus. Termitur menyelesaikan masalah terminal yang berceceran dan kehilangan konteks project dengan menghadirkan sistem tab berbasis project, sidebar terstruktur, dan split pane — semuanya dalam satu aplikasi terminal yang ringan dan efisien.

---

## 2. Target Platform

| Platform | Status |
|---|---|
| Windows | ✅ Fase 1 |
| Linux | ✅ Fase 1 |
| macOS | ⏳ Future |

---

## 3. Tech Stack

| Komponen | Teknologi |
|---|---|
| Language | Rust |
| TUI Framework | ratatui |
| Terminal Control | crossterm |
| Async Runtime | tokio |
| PTY Handling | portable-pty |
| Config Serialization | serde + toml |
| Config Path Detection | dirs |
| Git Detection | cek folder `.git` (tanpa git2) |
| Clipboard | arboard |
| Unicode Layout | unicode-width |
| Logging | tracing + tracing-appender |

---

## 4. Tagline & Branding

- **Nama:** Termitur
- **Tagline:** Your terminal, now structured.
- **Tema:** Dark only (default terminal adalah hitam)

---

## 5. Mode Aplikasi

Termitur dijalankan via CLI dengan dua mode:

```bash
termitur          # TUI mode — default, full ratatui experience
termitur --plain  # Plain text mode — no TUI, teks biasa
```

- Mode ditentukan dari **flag saat pemanggilan**, bukan dari config
- Welcome screen menyesuaikan mode yang dipilih
- Mode tidak disimpan di config — user menentukan sendiri setiap kali memanggil

---

## 6. Arsitektur Folder Project

```
termitur/
├── Cargo.toml
├── README.md
├── config/
│   └── default.toml
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── action.rs              # Action system (Action::NewTab, dll)
│   ├── config/
│   │   ├── mod.rs
│   │   ├── loader.rs
│   │   └── schema.rs
│   ├── terminal/
│   │   ├── mod.rs
│   │   ├── session.rs
│   │   ├── pane.rs
│   │   └── tab.rs
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── tui/
│   │   │   ├── mod.rs
│   │   │   ├── components/
│   │   │   │   ├── sidebar.rs
│   │   │   │   ├── terminal.rs
│   │   │   │   └── status_bar.rs
│   │   │   └── welcome.rs
│   │   └── plain/
│   │       └── mod.rs
│   ├── git/
│   │   └── detector.rs
│   └── keybinding/
│       └── mod.rs
└── assets/
```

---

## 7. Welcome Screen

Ditampilkan hanya saat **first run** (deteksi via ada/tidaknya config file).

```
Welcome to Termitur
────────────────────
Your terminal, now structured.

[1] Default Shell
    ● bash  ○ zsh  ○ powershell  ○ fish

[ Get Started ]
```

- TUI mode → welcome screen ratatui (box, border, navigasi arrow key)
- Plain mode → welcome screen teks biasa
- Setelah setup selesai, config tersimpan dan welcome screen tidak muncul lagi

---

## 8. Layout & UI

### Struktur Utama

```
┌──────────────────────────────────────────────────┐
│ Sidebar       │ Terminal Area                    │
│               │                                  │
│ Termitur 🟢  │  $ npm run dev                   │
│ Imarah        │                                  │
│ my-app   🟢  │                                  │
│               │                                  │
│               │                                  │
├───────────────┤                                  │
│ + Open Folder │                                  │
└───────────────┴──────────────────────────────────┘
```

### Sidebar

- Posisi: kiri
- Konten: nama folder (parent directory) di kiri, badge git di kanan
- Badge 🟢 muncul jika folder memiliki `.git` (git init terdeteksi)
- Tidak ada badge jika belum git init
- Tombol **Open Folder** di bagian bawah sidebar
- Saat folder dipilih → yang dibaca adalah **parent folder** sebagai project root
- Sidebar scrollable via `StatefulWidget` ratatui — tidak ada batas maksimal tab
- Jika dua tab punya nama folder sama, tampilkan sub-label path singkat saat tab di-hover:
  ```
  backend
  .../project-a/backend
  ```

### Split Pane

```
Ctrl+\   → Split vertical (kiri-kanan), default 50/50
Ctrl+-   → Split horizontal (atas-bawah), default 50/50
```

- Default split selalu **50/50**
- User bisa adjust ratio manual dengan drag separator
- Ratio disimpan dalam persentase (bukan pixel absolut)

---

## 9. Keybinding

| Shortcut | Aksi |
|---|---|
| `Ctrl+N` | Buka tab baru |
| `Ctrl+Tab` | Pindah tab (maju) |
| `Ctrl+Shift+Tab` | Pindah tab (mundur) |
| `Ctrl+E` | Exit Termitur |
| `Ctrl+R` | Rename tab aktif |
| `Ctrl+G` | Add tab ke group |
| `Ctrl+W` | Tutup pane aktif |
| `Ctrl+\` | Split vertical |
| `Ctrl+-` | Split horizontal |
| `Alt+←↑↓→` | Navigasi antar pane |
| `Ctrl+Shift+C` | Copy ke system clipboard |

> Semua keybinding dapat di-customize via `config.toml` untuk mengakomodasi preferensi user (Vim, Bash, dll).

---

## 10. Context Menu (Right-click)

Klik kanan pada tab di sidebar menampilkan context menu:

```
┌─────────────────┐
│ Rename    Ctrl+R│
│ Add Group Ctrl+G│
│ Delete    Ctrl+W│
└─────────────────┘
```

- Mouse support sebagai **primary**
- Keyboard shortcut tetap tersedia sebagai **bonus** (bukan fallback)
- Target user adalah developer enthusiast dengan terminal emulator modern

---

## 11. Tab Management

- Tab dapat di-**rename** secara manual
- Tab dapat di-**drag and drop** untuk reorder
- Tab dapat dikelompokkan dalam **group**
- Semua aksi tersedia via right-click context menu

---

## 12. PTY & Shell

- Shell di-spawn menggunakan **portable-pty**
- Mode inheritance: **Opsi B — inherit environment parent process**
  - Shell baru mendapat semua env vars dari Termitur (PATH, HOME, NVM_DIR, dll)
  - Behavior default PTY, tidak perlu coding ekstra
  - User tidak perlu setup ulang environment di dalam Termitur

---

## 13. Tab Persistence (Level 3)

Saat Termitur ditutup dan dibuka kembali, yang di-restore:

| Data | Disimpan |
|---|---|
| Nama tab | ✅ |
| Path folder | ✅ |
| Urutan tab | ✅ |
| Grup tab | ✅ |
| Tab aktif terakhir | ✅ |
| Split direction (vertical/horizontal) | ✅ |
| Split ratio (persentase, misal 50/50) | ✅ |
| Isi terminal / output history | ❌ (proses sudah mati) |
| Running process | ❌ (proses sudah mati) |

---

## 14. Config File

- Format: **TOML**
- Path: **auto-detect** berdasarkan platform

```
Linux   → ~/.config/termitur/config.toml  (XDG standard)
Windows → %AppData%\termitur\config.toml
```

---

## 15. Error Handling UX

### Skenario 1 — Folder tidak ditemukan

```
Sidebar   : badge 🔴
Pane      : ⚠ Folder tidak ditemukan: ~/projects/Termitur
              [Relocate Folder]  [Close Tab]
```

- **Relocate Folder** → user re-point tab ke path baru
- **Close Tab** → tab dihapus

### Skenario 2 — Shell crash

```
Pane      : ⚠ Shell process terminated unexpectedly
              [Restart Shell]  [Close Pane]
```

### Skenario 3 — Permission error

```
Sidebar   : badge 🔴
Pane      : ⚠ Permission denied: ~/projects/Termitur
              [Close Tab]
```

---

## 16. Logging

- Menggunakan crate `tracing` + `tracing-appender`
- Log disimpan di:
  ```
  Linux   → ~/.config/termitur/logs/termitur.log
  Windows → %AppData%\termitur\logs\termitur.log
  ```
- **Default log level: ERROR + WARN**
- Bisa dinaikkan via flag:
  ```bash
  termitur --log-level debug
  ```
- Log rotation otomatis: **harian** atau saat ukuran mencapai **10MB**

---

## 17. Update Mechanism

- Saat Termitur dibuka, cek versi terbaru secara otomatis
- Jika ada update, tampilkan notifikasi:
  ```
  New version available: v0.2.0
  Run 'termitur --update' to update
  ```
- **Keputusan update tetap di tangan user**
- Tidak ada auto-update

---

## 18. Distribusi

| Fase | Platform | Metode |
|---|---|---|
| Fase 1 | Windows + Linux | GitHub Releases (binary) |
| Fase 2 | Windows | winget |
| Fase 2 | Linux | AUR + `cargo install` |

Build pipeline via **GitHub Actions** — auto-build saat push tag.

```
GitHub Releases
├── termitur-windows-x86_64.exe
├── termitur-linux-x86_64
└── checksums.txt
```

---

## 19. Development Roadmap

| Urutan | Fase | Deskripsi |
|---|---|---|
| 1 | **A** | Scaffold project + config system |
| 2 | **C** | Core terminal + PTY |
| 3 | **B** | Welcome screen TUI |

---

## 20. Resolved Questions

Semua open questions dari sesi diskusi telah dijawab dan di-adopt:

| # | Pertanyaan | Keputusan |
|---|---|---|
| Q1 | First run detection | Cek keberadaan `config.toml` — jika tidak ada → jalankan wizard |
| Q2 | Sidebar overflow | Tidak ada tab limit, sidebar scrollable via `StatefulWidget` ratatui |
| Q3 | Naming conflict | Sub-label path singkat muncul saat tab di-hover |
| Q4 | Keybinding conflict | Default `Ctrl+W`, seluruh keybinding customizable via `config.toml` |
| Q5 | Minimum terminal size | Jika < 60x15 → tampilkan `"Window too small to render Termitur"` |
| Q6 | Copy paste | `arboard` crate — `Ctrl+Shift+C` di v1.0.0, mouse selection di v1.1.0 |
| Q7 | Encoding & locale | Rust native UTF-8 + `unicode-width` untuk akurasi layout CJK/emoji |
| Q8 | Log rotation | `tracing-appender` — rotasi harian atau per 10MB |

---

## 21. Architectural Decisions (dari Review)

Dua keputusan arsitektur tambahan yang di-adopt berdasarkan review:

### Action System
Semua input tidak memanggil fungsi UI langsung, melainkan emit `Action`:
```rust
// Contoh
Ctrl+N → Action::NewTab
Ctrl+W → Action::ClosePane
Ctrl+R → Action::RenameTab
```
Memudahkan unit testing logika bisnis tanpa harus render UI.

### Component-Based UI
UI dipecah menjadi komponen independen di `ui/tui/components/`:
- `Sidebar` — render daftar tab + badge
- `MainTerminal` — render area terminal + pane
- `StatusBar` — render bar bawah (info tab aktif, mode, dll)

Fungsi `draw` utama tetap pendek dan mudah dibaca.

---

*PRD ini dibuat berdasarkan sesi diskusi Termitur v1.0.0 dan telah difinalisasi. Siap untuk tahap Scaffolding (Fase A).*
