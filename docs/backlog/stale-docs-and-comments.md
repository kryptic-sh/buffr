# Stale docs and comments

2026-12-23

Found by reading.

- `tests/e2e/pages/README.md` describes a `buffr-app --e2e-script` harness that
  nothing else names, and points to a `tests/e2e/README.md` that does not exist.
- `docs/site/dev.md` says to re-run `cargo xtask fetch-cef` after a `cef` bump
  without deleting `vendor/cef/<platform>/` first, and a populated directory is
  skipped.
- The module docs of `xtask/src/main.rs` say `fetch-cef` takes CEF 147 by
  default; `CEF_VERSION_PREFIX` says otherwise.
- The pre-push commands under "Contributing" in `README.md` lack `--workspace`.
- `rustfmt.toml` sets edition 2021; the workspace is on 2024.
- The `wayr` and `bridge` feature comments in `crates/buffr-modal/Cargo.toml`
  say `buffr-app` enables `wayr` on Linux; it enables only `bridge`.
- The module doc of `buffr-cef`'s `handlers.rs` lists three handlers through
  `make_load_handler` and two sister functions, which do not exist.
- `buffr-cef`'s `host.rs` docs still describe a softbuffer compositor and a
  windowed mode.
- `buffr-webkit`'s `runtime.rs`: the module doc says tabs fail to open until the
  GObject subclasses land, and comments by the signal wiring say TLS errors are
  auto-allowed, which `on_load_failed_with_tls_errors` does not do.
- `crates/buffr-webkit/Cargo.toml` puts `wpe_subclasses.c` under
  `src/platform/`; it is in `csrc/`.
- The browser flags' help texts in `crates/buffr-cli/src/lib.rs` carry
  development notes ("Phase 3", "Smoke-test flag", "Debug aid until UI lands"),
  which `buffr --man` and the completions now show users.
- `book.toml` redirects `/docs/backlog.html` to a page the book does not have.
