# What the reviews did not cover

2026-08-30

From the last whole-codebase sweep (`3bdd7ec`):

- `apps/buffr-app`, `apps/buffr` and `apps/buffr-helper`: only the headline
  findings survived; the reviewer's full report was lost, and `main.rs` was read
  only along the traced paths.
- The later arms of `buffr-core`'s `context_menu.rs`: only the entry was traced.
- `tests/e2e/render_*` beyond the diff under review, the `cef` crate's
  internals, and dependency sources (`fontdue`, `notify` and `wayland` were read
  through their docs).
- The `pkg/homebrew` and `pkg/scoop` templates.
- Platform-gated code was read, never run: `buffr-webkit`, the macOS and Windows
  idle inhibitors, the `#[cfg(windows)]` arms and the non-Linux windowing paths.
