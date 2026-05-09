# Contributing to Termitur

Thank you for your interest in contributing to Termitur! We welcome pull requests, bug reports, and suggestions from the community.

## Development Environment Setup

1. Make sure you have the latest stable version of [Rust](https://www.rust-lang.org/) installed.
2. Fork the repository on GitHub.
3. Clone your fork locally:
   ```bash
   git clone https://github.com/YOUR-USERNAME/termitur.git
   cd termitur
   ```

## Development Guidelines

- **Strict No-Unwrap Rule**: Never use `.unwrap()` in production code. Use the `?` operator and propagate errors correctly utilizing our `thiserror` based custom error types.
- **Formatting and Linting**: Ensure your code passes all linters and is correctly formatted before submitting a PR.
  ```bash
  cargo fmt --all
  cargo clippy --all-targets --all-features -- -D warnings
  ```
- **Testing**: All new features must include appropriate tests. Run the test suite using:
  ```bash
  cargo test
  ```
  Ensure all tests are green (`cargo test` passes).
- **Asynchronous Code**: For long-running or network tasks, ensure you spawn a background task (e.g., `tokio::spawn`) rather than blocking the main render loop. Termitur guarantees startup < 500ms.

## Submitting a Pull Request

1. Create a new branch for your feature or bug fix:
   ```bash
   git checkout -b feature/my-new-feature
   ```
2. Commit your changes. Write clear and descriptive commit messages following the Conventional Commits format (e.g., `feat(ui): add new setting for colors`, `fix(pty): resolve crash on exit`).
3. Push to your branch and open a Pull Request against the `main` branch of the official repository.
4. The CI pipeline will automatically run `clippy` and tests on your PR. Make sure it passes.

We will review your PR as soon as possible. Thank you!
