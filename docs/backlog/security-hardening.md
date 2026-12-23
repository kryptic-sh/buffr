# Hardening left from the audits

2026-08-05

Each is correct today or needs a local user or an odd setup.

- `resolve_default_dir` (`buffr-config`) returns a relative
  `downloads.default_dir` as is, against its doc's "absolute only", so downloads
  land relative to the working directory.
- The stores open their databases without `SQLITE_OPEN_NOFOLLOW`, so a symlinked
  database path is followed.
- Windows `%TEMP%\buffr` is created with no owner or ACL check.
- Unix signal forwarding has a pgid-reuse window of milliseconds between reaping
  the child and clearing `child_pid_slot`.
- `session.json` persists the raw loopback URL, auth token included, for
  `buffr://` pages. History has skipped those URLs since `b3b8aac`; the session
  file does not.
- A permissions origin is stored verbatim: a missing one becomes `""` and would
  match later requests with no origin, and case variants make duplicate sticky
  rows. CEF canonicalizes today.
- `UpdateChecker` puts `github_repo` into the URL with its characters unchecked;
  `validate` requires only one inner slash.
- Popup re-routes pass page-supplied URLs to `open_tab` with no scheme gate;
  Chromium blocks renderer-initiated `file:`.
- The internal server sends no `Cross-Origin-Resource-Policy: same-origin`.
- A tar symlink entry is created unchecked by the CEF extraction in `xtask`.
  `unpack_in` blocks writes through it, so only dangling links can stay in
  `vendor/cef/`.
- The downloads store casts `u64` to `i64`. It round-trips, but a future
  `ORDER BY` on those columns would see negatives.
