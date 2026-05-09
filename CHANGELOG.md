# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-05-09

### Added
- **Core TUI Framework**: Stable and smooth terminal user interface built with `ratatui` and `crossterm`.
- **Advanced State Management**: Application state and actions cleanly separated.
- **Config Loader & Generator**: Automatic `config.toml` creation, user-customizable keybindings and shells.
- **Tab & Pane System**: Powerful terminal multiplexing. Support for vertical and horizontal splits.
- **Git Detector**: Native detection of active Git repositories showing "🟢" indicator directly on the sidebar.
- **PTY Session Interfacing**: Native PTY support using `portable-pty` handling bash, zsh, powershell, and fish.
- **Event Forwarding**: Accurate passing of inputs from the UI to the PTY processes.
- **Structured Status Bar**: Informational bottom bar with current tab status, path resolving, git detection status, and update alerts.
- **Welcome Screen**: Clean first-time welcome interface for setup.
- **Action Abstraction Loop**: Command handling mapped smoothly via `action.rs`.
- **Error Handling & Logging**: Fully integrated `tracing` framework with daily rolling logs handling shell crashes and missing directories without panicking.
- **Persistence State**: The workspace seamlessly saves its current state (tabs, pane splits, grouping, directories) on exit and restores it on the next launch.
- **Background Update Checker**: Checks for GitHub releases in the background using `ureq` and displays notifications smoothly via the status bar. 
- **Automated CI/CD**: Added GitHub Actions workflows for continuous integration (Clippy & Test) and release automation (Linux/Windows).
