# Development Phases — Termitur v1.0.0
> **"Your terminal, now structured."**
> Bottom-up development approach — fondasi dulu, tampilan terakhir.

---

## Overview

| Phase | Nama | Kategori | Status |
|---|---|---|---|
| 0 | Project Setup & Tooling | Foundation | ✅ Done |
| 1 | Core Data Layer | Foundation | ✅ Done |
| 2 | Config System | Foundation | ✅ Done |
| 3 | PTY & Shell Engine | Core Engine | ✅ Done |
| 4 | Action System | Core Engine | ✅ Done |
| 5 | Git Detector & File System | Core Engine | ✅ Done |
| 6 | TUI Foundation | UI Layer | ✅ Done |
| 7 | UI Components | UI Layer | ✅ Done |
| 8 | Welcome Screen | UI Layer | ✅ Done |
| 9 | Keybinding & Mouse | UI Layer | ✅ Done |
| 10 | Error Handling & Logging | Hardening | ⏳ Todo |
| 11 | Persistence | Hardening | ⏳ Todo |
| 12 | Update Checker | Hardening | ⏳ Todo |
| 13 | Polish & Distribution | Release | ⏳ Todo |

---

## Phase 0 — Project Setup & Tooling

**Tujuan:** Menyiapkan fondasi project Rust yang siap dikembangkan secara kolaboratif dan konsisten.

### Tasks:
- [x] `cargo new termitur --bin` — inisialisasi project
- [x] Setup struktur folder sesuai arsitektur PRD
- [x] Isi `Cargo.toml` dengan semua dependencies awal:
  ```toml
  [dependencies]
  ratatui = "0.26"
  crossterm = "0.27"
  tokio = { version = "1", features = ["full"] }
  portable-pty = "0.8"
  serde = { version = "1", features = ["derive"] }
  toml = "0.8"
  dirs = "5"
  arboard = "3"
  unicode-width = "0.1"
  tracing = "0.1"
  tracing-appender = "0.2"
  tracing-subscriber = "0.3"
  ```
- [x] Setup `.gitignore` (target/, .env, *.log)
- [x] Setup `rustfmt.toml` untuk code style consistency
- [x] Setup `clippy.toml` untuk linting rules
- [x] Inisialisasi Git repository
- [x] Buat `README.md` dasar (nama, tagline, cara build)
- [x] Verifikasi `cargo build` berjalan tanpa error

### Deliverable:
Project dapat di-`cargo build` dan `cargo run` menghasilkan binary kosong yang berjalan tanpa crash.

---

## Phase 1 — Core Data Layer

**Tujuan:** Mendefinisikan semua struct dan enum inti sebagai "kontrak data" seluruh aplikasi. Tidak ada logic, tidak ada IO — murni tipe data.

### Tasks:
- [x] Buat `src/terminal/tab.rs`:
  ```rust
  pub struct Tab {
      pub id: Uuid,
      pub name: String,
      pub path: PathBuf,
      pub git_status: GitStatus,
      pub panes: Vec<Pane>,
      pub active_pane: usize,
      pub group: Option<String>,
  }
  ```
- [x] Buat `src/terminal/pane.rs`:
  ```rust
  pub struct Pane {
      pub id: Uuid,
      pub split: SplitDirection,
      pub ratio: f32,          // 0.5 = 50/50
  }

  pub enum SplitDirection {
      Vertical,
      Horizontal,
      None,
  }
  ```
- [x] Buat `src/config/schema.rs`:
  ```rust
  pub struct Config {
      pub default_shell: Shell,
      pub tabs: Vec<TabState>,
      pub keybindings: KeybindingMap,
  }

  pub enum Shell {
      Bash,
      Zsh,
      PowerShell,
      Fish,
  }
  ```
- [x] Buat `src/git/detector.rs` — enum `GitStatus { Initialized, NotInitialized }`
- [x] Buat `src/app.rs` — struct `AppState` yang menampung semua state global
- [x] Tulis unit tests untuk semua struct (serialize/deserialize)

### Deliverable:
Semua tipe data terdefinisi, `cargo test` hijau, tidak ada warning.

---

## Phase 2 — Config System

**Tujuan:** Termitur bisa membaca dan menulis config TOML, mendeteksi first run, dan menentukan config path berdasarkan platform.

### Tasks:
- [x] Buat `src/config/loader.rs`:
  - [x] Fungsi `get_config_path()` — auto-detect XDG (Linux) vs AppData (Windows)
  - [x] Fungsi `config_exists()` → bool — untuk first run detection
  - [x] Fungsi `load_config()` → Result<Config>
  - [x] Fungsi `save_config(config: &Config)` → Result<()>
  - [x] Fungsi `create_default_config(shell: Shell)` → Config
- [x] Buat `config/default.toml` sebagai template config awal:
  ```toml
  [general]
  default_shell = "bash"

  [keybindings]
  new_tab = "Ctrl+N"
  close_pane = "Ctrl+W"
  split_vertical = "Ctrl+\\"
  split_horizontal = "Ctrl+-"
  exit = "Ctrl+E"
  rename_tab = "Ctrl+R"
  add_group = "Ctrl+G"
  copy = "Ctrl+Shift+C"
  next_tab = "Ctrl+Tab"
  prev_tab = "Ctrl+Shift+Tab"

  [tabs]
  # Tab states akan diisi otomatis oleh aplikasi
  ```
- [x] Tulis unit tests:
  - [x] Config berhasil dibuat dari default
  - [x] Config berhasil di-serialize ke TOML
  - [x] Config berhasil di-deserialize dari TOML
  - [x] Path detection benar di masing-masing platform

### Deliverable:
`cargo test` hijau. Config dapat dibuat, dibaca, dan ditulis ke disk dengan benar.

---

## Phase 3 — PTY & Shell Engine

**Tujuan:** Termitur dapat spawn shell process dengan PTY, inherit environment parent, dan melakukan I/O ke shell tersebut.

### Tasks:
- [x] Buat `src/terminal/session.rs`:
  - [x] Fungsi `spawn_shell(shell: Shell, path: PathBuf)` → Result<PtySession>
  - [x] Struct `PtySession` yang wraps `portable-pty` child process
  - [x] Fungsi `write_to_shell(session: &PtySession, input: &str)`
  - [x] Fungsi `read_from_shell(session: &PtySession)` → String
  - [x] Fungsi `resize_pty(session: &PtySession, cols: u16, rows: u16)`
  - [x] Fungsi `kill_session(session: PtySession)`
- [x] Pastikan shell di-spawn dengan:
  - [x] `cd` otomatis ke `path` yang diberikan
  - [x] Inherit semua env vars dari parent process
  - [x] Shell sesuai config (bash/zsh/powershell/fish)
- [x] Handle Windows ConPTY vs Linux PTY secara transparan via `portable-pty`
- [x] Tulis integration test:
  - [x] Spawn bash, kirim `echo hello`, terima output `hello`
  - [x] Spawn shell dengan path tertentu, verifikasi `pwd` sesuai

### Deliverable:
Shell dapat di-spawn, menerima input, dan menghasilkan output yang bisa dibaca oleh Termitur.

---

## Phase 4 — Action System

**Tujuan:** Semua interaksi user (keyboard, mouse) direpresentasikan sebagai `Action` yang di-dispatch ke handler, bukan memanggil fungsi UI langsung.

### Tasks:
- [x] Buat `src/action.rs`:
  ```rust
  pub enum Action {
      // Tab management
      NewTab,
      CloseTab(TabId),
      RenameTab(TabId, String),
      SwitchTab(TabId),
      NextTab,
      PrevTab,
      AddToGroup(TabId, String),

      // Pane management
      SplitVertical,
      SplitHorizontal,
      ClosePane(PaneId),
      FocusPane(Direction),
      ResizePane(PaneId, f32),

      // Shell
      SendInput(PaneId, String),
      RestartShell(PaneId),

      // App
      OpenFolder(PathBuf),
      CopyToClipboard(String),
      Exit,
      NoOp,
  }
  ```
- [x] Buat `ActionDispatcher` di `src/app.rs`:
  - [x] Fungsi `dispatch(action: Action)` → update AppState
  - [x] Setiap action mengubah state, bukan langsung render UI
- [x] Tulis unit tests untuk setiap action:
  - [x] `NewTab` → tab list bertambah 1
  - [x] `CloseTab` → tab list berkurang 1
  - [x] `SplitVertical` → pane bertambah dengan ratio 0.5
  - [x] dll

### Deliverable:
Semua action terdefinisi dan dapat di-dispatch. Logic bisnis teruji tanpa menyentuh UI.

---

## Phase 5 — Git Detector & File System

**Tujuan:** Termitur dapat mendeteksi status git sebuah folder, menangani naming conflict, dan memvalidasi keberadaan folder.

### Tasks:
- [x] Implementasi `src/git/detector.rs`:
  - [x] Fungsi `detect_git(path: &PathBuf)` → `GitStatus`
  - [x] Logic: cek apakah `path/.git` exist sebagai directory
  - [x] Cek recursive ke parent jika perlu (untuk nested project)
- [x] Implementasi folder validation di `src/terminal/tab.rs`:
  - [x] Fungsi `validate_path(path: &PathBuf)` → `PathStatus`
  - [x] Enum `PathStatus { Ok, NotFound, PermissionDenied }`
- [x] Implementasi naming conflict detection:
  - [x] Fungsi `resolve_display_name(tabs: &[Tab], tab: &Tab)` → `DisplayName`
  - [x] Struct `DisplayName { label: String, sublabel: Option<String> }`
  - [x] Jika nama unik → sublabel `None`
  - [x] Jika nama duplikat → sublabel berisi path singkat
- [x] Tulis unit tests:
  - [x] Folder dengan `.git` → `GitStatus::Initialized`
  - [x] Folder tanpa `.git` → `GitStatus::NotInitialized`
  - [x] Dua tab `backend` → keduanya punya sublabel berbeda
  - [x] Path tidak ada → `PathStatus::NotFound`

### Deliverable:
Git detection akurat, naming conflict resolved, path validation berjalan di Windows dan Linux.

---

## Phase 6 — TUI Foundation

**Tujuan:** Setup render loop ratatui + crossterm yang berjalan stabil, dengan layout dasar (sidebar + terminal area) meski belum berisi konten nyata.

### Tasks:
- [x] Setup crossterm raw mode dan alternate screen di `src/main.rs`
- [x] Buat main render loop di `src/app.rs`:
  ```rust
  loop {
      terminal.draw(|frame| ui::draw(frame, &app_state))?;
      if let Some(event) = crossterm::event::poll()? {
          let action = keybinding::handle_event(event);
          app.dispatch(action);
      }
      if app_state.should_quit { break; }
  }
  ```
- [x] Buat `src/ui/tui/mod.rs` — fungsi `draw(frame, state)` utama
- [x] Layout dasar menggunakan `ratatui::layout::Layout`:
  - [x] Split horizontal: sidebar (20%) + terminal area (80%)
  - [x] Sidebar area kosong dengan border
  - [x] Terminal area kosong dengan border
- [x] Handle terminal resize event → re-render otomatis
- [x] Handle minimum size (< 60x15) → tampilkan pesan:
  ```
  Window too small to render Termitur
  Minimum: 60x15
  ```
- [x] Setup `--plain` flag di `src/main.rs` — masuk ke plain mode, skip TUI

### Deliverable:
Jalankan `termitur` → muncul layout dua kolom dengan border. `Ctrl+E` untuk keluar. Resize terminal → layout menyesuaikan.

---

## Phase 7 — UI Components

**Tujuan:** Mengisi layout dengan komponen UI yang fungsional — Sidebar, MainTerminal, dan StatusBar.

### Tasks:

#### Sidebar (`src/ui/tui/components/sidebar.rs`):
- [x] Render daftar tab menggunakan `StatefulWidget` (scrollable)
- [x] Setiap tab item: `[nama tab]` di kiri, `🟢` di kanan jika git init
- [x] Tab aktif di-highlight dengan warna berbeda
- [x] Jika naming conflict → tampilkan sublabel saat tab di-hover
- [x] Tombol `+ Open Folder` di bagian bawah sidebar
- [x] Scroll indicator jika tab lebih dari visible area

#### MainTerminal (`src/ui/tui/components/terminal.rs`):
- [x] Render output PTY session ke area terminal
- [x] Support split pane: vertical dan horizontal
- [x] Render separator antar pane (bisa di-drag — Phase 9)
- [x] Pane aktif punya border highlight
- [x] Handle resize pane saat window di-resize

#### StatusBar (`src/ui/tui/components/status_bar.rs`):
- [x] Render di bagian bawah layar (1 baris)
- [x] Konten: nama tab aktif | path | git status | mode (TUI/Plain)
- [x] Contoh: `Termitur | ~/projects/termitur | git ✓ | TUI`

### Deliverable:
Semua komponen ter-render dengan data dari `AppState`. Tab list muncul di sidebar, terminal output muncul di area terminal, status bar informatif.

---

## Phase 8 — Welcome Screen

**Tujuan:** Implementasi first run wizard yang muncul saat `config.toml` belum ada.

### Tasks:
- [x] Buat `src/ui/tui/welcome.rs`:
  - [x] Cek `config_exists()` saat startup — jika false → tampilkan welcome screen
  - [x] Layout welcome screen:
    ```
    ╔════════════════════════════╗
    ║   Welcome to Termitur      ║
    ║   Your terminal,           ║
    ║   now structured.          ║
    ╠════════════════════════════╣
    ║  Choose your default shell ║
    ║                            ║
    ║  ● bash   ○ zsh            ║
    ║  ○ powershell  ○ fish      ║
    ║                            ║
    ║      [ Get Started ]       ║
    ╚════════════════════════════╝
    ```
  - [x] Navigasi dengan arrow key + Enter
  - [x] Tombol `Get Started` → save config → masuk ke app utama
- [x] Buat `src/ui/plain/welcome.rs` — versi plain text dari welcome screen
- [x] Setelah welcome screen selesai → `config.toml` terbuat → tidak muncul lagi

### Deliverable:
First run → welcome screen muncul → pilih shell → masuk app. Run kedua → langsung masuk app.

---

## Phase 9 — Keybinding & Mouse

**Tujuan:** Semua keybinding berfungsi, dapat di-customize via config, mouse support untuk sidebar dan pane resize, copy via arboard.

### Tasks:

#### Keybinding Engine (`src/keybinding/mod.rs`):
- [x] Parse keybinding dari `config.toml` ke `KeybindingMap`
- [x] Fungsi `handle_event(event: Event, map: &KeybindingMap)` → `Action`
- [x] Implementasi semua default keybinding:
  - [x] `Ctrl+N` → `Action::NewTab`
  - [x] `Ctrl+Tab` / `Ctrl+Shift+Tab` → `Action::NextTab` / `Action::PrevTab`
  - [x] `Ctrl+E` → `Action::Exit`
  - [x] `Ctrl+R` → `Action::RenameTab` (via config map)
  - [x] `Ctrl+G` → `Action::AddToGroup` (via config map)
  - [x] `Ctrl+W` → `Action::ClosePane`
  - [x] `Ctrl+\` → `Action::SplitVertical`
  - [x] `Ctrl+-` → `Action::SplitHorizontal`
  - [x] `Alt+←↑↓→` → `Action::FocusPane`
  - [x] `Ctrl+Shift+C` → `Action::CopyToClipboard`

#### Mouse Support:
- [x] Mouse capture diaktifkan (`EnableMouseCapture`) di `main.rs`
- [ ] Klik tab di sidebar → `Action::SwitchTab` (memerlukan koordinat-to-TabId mapping)
- [ ] Klik `+ Open Folder` → buka folder picker (native dialog atau inline input)
- [ ] Right-click tab → tampilkan context menu (Rename, Add Group, Delete)
- [x] Drag/Scroll sidebar → `Action::PrevTab` / `Action::NextTab`

#### Clipboard (`arboard`):
- [x] `Ctrl+Shift+C` → copy konten pane aktif ke system clipboard
- [x] Implementasi `CopyToClipboard` action handler menggunakan `arboard`

### Deliverable:
Semua keybinding berfungsi. Right-click context menu muncul. Copy paste ke system clipboard berjalan di Windows dan Linux.

---

## Phase 10 — Error Handling & Logging

**Tujuan:** Semua skenario error tertangani dengan baik, logging berjalan dengan rotasi otomatis.

### Tasks:

#### Logging:
- [ ] Setup `tracing` + `tracing-appender` di `src/main.rs`
- [ ] Log path auto-detect sesuai platform
- [ ] Log rotation: harian atau per 10MB
- [ ] Default level: ERROR + WARN
- [ ] Flag `--log-level debug` untuk verbose logging
- [ ] Tambahkan log di semua titik kritis (spawn shell, config load, tab restore)

#### Error Handling UI:
- [ ] Skenario 1 — Folder tidak ditemukan:
  - [ ] Badge 🔴 di sidebar
  - [ ] Pesan + tombol `[Relocate Folder]` dan `[Close Tab]` di pane
  - [ ] `Relocate Folder` → input path baru → update tab
- [ ] Skenario 2 — Shell crash:
  - [ ] Pesan + tombol `[Restart Shell]` dan `[Close Pane]` di pane
  - [ ] `Restart Shell` → spawn ulang shell di path yang sama
- [ ] Skenario 3 — Permission denied:
  - [ ] Badge 🔴 di sidebar
  - [ ] Pesan + tombol `[Close Tab]` di pane

### Deliverable:
Semua skenario error menampilkan UI yang informatif. Log tersimpan dan ter-rotate otomatis.

---

## Phase 11 — Persistence

**Tujuan:** State tab (termasuk split layout) tersimpan saat app ditutup dan ter-restore saat dibuka kembali.

### Tasks:
- [ ] Extend `config/schema.rs` dengan `TabState`:
  ```rust
  pub struct TabState {
      pub id: Uuid,
      pub name: String,
      pub path: PathBuf,
      pub group: Option<String>,
      pub split: Option<SplitState>,
  }

  pub struct SplitState {
      pub direction: SplitDirection,
      pub ratio: f32,
  }
  ```
- [ ] Simpan state saat `Action::Exit`:
  - [ ] Serialize semua tab + split ratio ke `config.toml`
  - [ ] Catat tab yang aktif terakhir
- [ ] Restore state saat startup:
  - [ ] Baca `tabs` dari `config.toml`
  - [ ] Validasi setiap path (cek exist + permission)
  - [ ] Spawn shell untuk setiap tab
  - [ ] Restore split layout dengan ratio yang tersimpan
  - [ ] Set active tab sesuai yang tersimpan
- [ ] Handle edge case:
  - [ ] Path tidak ada lagi → tampilkan error state (Phase 10)
  - [ ] Config korup → fallback ke default, log warning

### Deliverable:
Tutup Termitur → buka lagi → semua tab + split layout ter-restore persis seperti saat ditutup.

---

## Phase 12 — Update Checker

**Tujuan:** Termitur mengecek versi terbaru dari GitHub Releases saat startup dan menampilkan notifikasi jika ada update.

### Tasks:
- [ ] Tambah dependency HTTP client ringan (`ureq` atau `reqwest` dengan minimal features)
- [ ] Buat `src/updater.rs`:
  - [ ] Fungsi `check_update(current_version: &str)` → `Option<String>` (versi baru)
  - [ ] Hit GitHub API: `https://api.github.com/repos/[user]/termitur/releases/latest`
  - [ ] Parse `tag_name` dari response JSON
  - [ ] Compare dengan `CARGO_PKG_VERSION`
  - [ ] Timeout 3 detik — jika gagal, silent (tidak block startup)
- [ ] Tampilkan notifikasi di StatusBar jika ada update:
  ```
  New version available: v0.2.0 — Run 'termitur --update' to update
  ```
- [ ] Flag `--update` → tampilkan instruksi download manual (belum auto-update)
- [ ] Jalankan update check secara async agar tidak block startup

### Deliverable:
Jika ada versi baru di GitHub Releases, notifikasi muncul di StatusBar. Jika tidak ada koneksi, app tetap berjalan normal.

---

## Phase 13 — Polish & Distribution

**Tujuan:** Termitur siap dirilis — binary bersih, CI/CD berjalan, dokumentasi lengkap.

### Tasks:

#### Polish:
- [ ] Review semua error message — pastikan informatif dan konsisten
- [ ] Review semua keybinding — pastikan tidak ada konflik tersembunyi
- [ ] Performance check — startup time < 500ms
- [ ] Memory usage check — idle < 50MB
- [ ] Test di Windows Terminal, Alacritty, dan terminal bawaan OS

#### CI/CD (GitHub Actions):
- [ ] Workflow `test.yml` — `cargo test` di setiap push/PR
- [ ] Workflow `clippy.yml` — `cargo clippy` di setiap push/PR
- [ ] Workflow `release.yml` — trigger saat push tag `v*`:
  ```yaml
  - Build Windows binary (x86_64-pc-windows-msvc)
  - Build Linux binary (x86_64-unknown-linux-gnu)
  - Upload ke GitHub Releases dengan checksums
  ```

#### Dokumentasi:
- [ ] Update `README.md`:
  - [ ] Installation (download binary)
  - [ ] Usage (cara pakai, keybinding cheatsheet)
  - [ ] Configuration (format config.toml)
  - [ ] Building from source
- [ ] Buat `CHANGELOG.md` untuk v1.0.0
- [ ] Buat `CONTRIBUTING.md` untuk kontributor

#### Release:
- [ ] Tag `v1.0.0` di Git
- [ ] Push tag → GitHub Actions build otomatis
- [ ] Verifikasi binary Windows + Linux berjalan dengan benar
- [ ] Publish GitHub Release dengan release notes

### Deliverable:
Binary `termitur-windows-x86_64.exe` dan `termitur-linux-x86_64` tersedia di GitHub Releases dan siap didownload.

---

## Dependency Map

```
Phase 0 (Setup)
    └── Phase 1 (Data Layer)
            ├── Phase 2 (Config)
            │       └── Phase 8 (Welcome Screen)
            ├── Phase 3 (PTY)
            │       └── Phase 4 (Action System)
            │               └── Phase 5 (Git & FS)
            │                       └── Phase 6 (TUI Foundation)
            │                               └── Phase 7 (UI Components)
            │                                       ├── Phase 9 (Keybinding & Mouse)
            │                                       ├── Phase 10 (Error Handling)
            │                                       ├── Phase 11 (Persistence)
            │                                       └── Phase 12 (Update Checker)
            │                                               └── Phase 13 (Polish & Release)
```

---

## Definition of Done (per Phase)

Sebuah phase dianggap **selesai** jika:

- [ ] Semua tasks ter-checklist
- [ ] `cargo build` sukses tanpa error
- [ ] `cargo test` hijau (semua test pass)
- [ ] `cargo clippy` tidak ada warning baru
- [ ] Deliverable phase bisa didemonstrasikan

---

*Dokumen ini adalah living document — update status setiap phase seiring development berlangsung.*