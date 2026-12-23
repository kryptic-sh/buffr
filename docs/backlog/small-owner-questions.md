# Small questions waiting on an answer

2026-08-05

## The Homebrew cask puts no `buffr` on `PATH`

It installs the man page and completions, but `pkg/homebrew/buffr.rb.in` has no
`binary` stanza. A bare one is likely not enough: `resolve_child_bin` in
`apps/buffr/src/main.rs` looks for `buffr-app` beside `current_exe()`, which on
macOS may name the symlink, not its target (not tried). Options: add a wrapper
script or canonicalize the path, or leave it.

Recommendation (not an answer): put `buffr` on `PATH` (wrapper or canonicalized
path, whoever implements it decides), since the cask's completions and man page
are for a command the user cannot run by name.

## A config switch for a real keyring

On Linux, cookies and passwords go to Chromium's basic store
(`--password-store=basic`, `crates/buffr-cef/src/app.rs`), which the code
comment calls plain text. It is forced because Chromium, with a Secret Service
present whose unlock fails, silently drops cookies (`d240093`). Options: keep it
forced, or add a setting that lets a user choose the keyring.

Recommendation (not an answer): keep it forced until someone asks, since nothing
in buffr would notice the cookies being dropped.
