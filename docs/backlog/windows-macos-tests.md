# No tests run on Windows or macOS

2026-08-01

CI runs tests on Linux only; the `windows` and `macos` jobs run clippy and a
smoke test. So `#[cfg(windows)]` and `#[cfg(target_os = "macos")]` code is
linted and never tested: the supervisor's Windows paths (exit codes, argument
quoting, the environment block) and
`apps/buffr/tests/restart_on_crash_windows.rs` run nowhere. Running the tests in
the `windows` job is the most valuable CI change left.

It will not be green at once. On a local Windows run (2026-11-17, Rust 1.100)
five tests failed, and whether they are new is unknown:

- all of `restart_on_crash_windows.rs`: the supervisor reports
  `CreateProcessW failed: Access is denied` for `cmd.exe`, inside and outside an
  agent sandbox;
- `image_copy::tests::agent_does_not_follow_redirects` and
  `view_source_scheme::tests::fetch_does_not_follow_redirects`; the first gets
  `ConnectionAborted` (os error 10053). A guess, not checked: the test server
  closes without reading the request, which Windows answers with a reset.
