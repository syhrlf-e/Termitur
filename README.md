# Termitur

**Your terminal, now structured.**

Termitur adalah aplikasi terminal terstruktur berbasis TUI (Terminal User Interface) yang dirancang untuk developer enthusiast yang sering bekerja dengan banyak terminal sekaligus. Termitur menyediakan manajemen sesi terminal yang mulus dan intuitif tanpa mengorbankan performa.

## 🚀 Fitur Utama

- **Tab & Pane Management**: Buat tab, bagi terminal secara vertikal maupun horizontal dengan mudah.
- **Git Integration**: Otomatis mendeteksi status repositori Git di direktori aktif.
- **Persistence State**: Menutup Termitur tak akan menghilangkan layout Anda; tab, grup, dan konfigurasi pane akan dipulihkan persis seperti saat Anda meninggalkannya.
- **Auto Updater**: Pengecekan versi terbaru secara berkala di latar belakang, tanpa membuat Anda menunggu.
- **Robust Error Handling**: Visual yang jelas (badge dan pesan UI) apabila folder proyek dihapus, atau shell mengalami masalah.
- **Cross-Platform**: Dukungan PTY asli di Linux (`bash`/`zsh`/`fish`) dan Windows (`PowerShell`).

## 📥 Instalasi

### Unduh Binary (Disarankan)

Anda bisa mengunduh rilis binary terbaru (Windows & Linux) langsung dari halaman rilis:
[GitHub Releases - Termitur](https://github.com/syahrul-efendi/termitur/releases/latest)

### Build dari Source

Pastikan Anda telah menginstal [Rust](https://www.rust-lang.org/tools/install).

```bash
git clone https://github.com/syahrul-efendi/termitur.git
cd termitur
cargo build --release
```

Hasil build akan berada di `target/release/termitur` (Linux) atau `target/release/termitur.exe` (Windows). Pindahkan ke folder di `PATH` Anda.

## ⌨️ Cheatsheet & Keybindings

Termitur dikendalikan sepenuhnya melalui keyboard shortcuts:

| Aksi | Shortcut Default |
| --- | --- |
| **New Tab** | `Ctrl+N` |
| **Close Tab/Pane** | `Ctrl+W` |
| **Next Tab** | `Ctrl+Tab` |
| **Previous Tab** | `Ctrl+Shift+Tab` |
| **Split Vertical** | `Ctrl+\` |
| **Split Horizontal** | `Ctrl+-` |
| **Rename Tab** | `Ctrl+R` |
| **Add to Group** | `Ctrl+G` |
| **Copy UUID** | `Ctrl+Shift+C` |
| **Exit** | `Ctrl+E` |

*Navigasi antar split pane menggunakan `Alt + Arrow Keys`.*

## ⚙️ Konfigurasi (`config.toml`)

Konfigurasi Termitur terletak di:
- **Windows**: `%AppData%\termitur\config.toml`
- **Linux**: `~/.config/termitur/config.toml`

File `config.toml` akan dibuat otomatis saat pertama kali aplikasi dijalankan. Anda dapat menyesuaikan `default_shell` (misal: `bash`, `zsh`, `powershell`, `fish`) dan memodifikasi `keybindings` sesuai preferensi Anda.

Contoh `config.toml`:

```toml
[general]
default_shell = "bash"

[keybindings]
new_tab = "Ctrl+N"
close_pane = "Ctrl+W"
split_vertical = "Ctrl+\\"
# ... dan lain-lain
```

## 🛠️ CLI Flags

- `termitur` — Menjalankan aplikasi secara normal.
- `termitur --plain` — Menjalankan dalam *Plain Mode* (tanpa TUI, misalnya untuk environment tanpa dukungan raw mode penuh).
- `termitur --log-level debug` — Menjalankan dengan mode debug untuk logging yang lebih verbose (log tersimpan di `%AppData%\termitur\logs` atau `~/.config/termitur/logs`).
- `termitur --update` — Menampilkan panduan untuk melakukan update versi terbaru.

## 📝 Kontribusi

Kami sangat menyambut kontribusi dari komunitas! Silakan baca [CONTRIBUTING.md](CONTRIBUTING.md) untuk panduan lengkap terkait standar kode, pull request, dan pengujian.
