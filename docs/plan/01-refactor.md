# 01: refactor for file size, seams, names and Rust idiom

## Status

Planned on 2026-12-23, asked for by the owner. Nothing is done. No slice starts
until the owner says so.

Sizes are from `003a0dc`. Production and test lines are counted apart, and
inline `#[cfg(test)]` modules count as tests.

**Read.** The code of every Rust production file over 500 lines,
`csrc/wpe_subclasses.c`, the `buffr-webkit` build script and `ci.yml`. Comment
lines were skipped in parts of this. Smaller Rust files were skimmed by their
item names, and so were the JavaScript assets and e2e scripts. Test modules and
the packaging templates were not read.

## Survey

| File                                          | Prod / tests  | Verdict                                                          |
| --------------------------------------------- | ------------- | ---------------------------------------------------------------- |
| `apps/buffr-app/src/main.rs`                  | 6,023 / 1,800 | move method groups to modules, then cut `main`                   |
| `crates/buffr-webkit/src/platform/runtime.rs` | 4,800 / 195   | delete (decision 2)                                              |
| `crates/buffr-cef/src/host.rs`                | 3,617 / 340   | `host/{engine,tabs,popup,input,view,hint,page}`                  |
| `xtask/src/main.rs`                           | 2,542 / 1,190 | `fetch`, `bundle`, `linux`, `windows`, `render`, `files`, `arch` |
| `apps/buffr-app/src/event_loop.rs`            | 2,157 / 0     | `key_router`, `engines`, `tick`                                  |
| `crates/buffr-cef/src/handlers.rs`            | 1,882 / 252   | `handlers/{popup,load,display,download,permission,context_menu}` |
| `crates/buffr-webkit/src/platform/engine.rs`  | 1,716 / 387   | delete (decision 2)                                              |
| `apps/buffr/src/main.rs`                      | 1,705 / 67    | `unix`, `windows`                                                |
| `apps/buffr-app/src/render.rs`                | 1,652 / 199   | leave: crcbl replaces it                                         |
| `.github/workflows/ci.yml`                    | 1,556         | packaging jobs to `package.yml`                                  |
| `crates/buffr-webkit/src/platform/worker.rs`  | 1,224 / 221   | delete (decision 2)                                              |
| `crates/buffr-webkit/csrc/wpe_subclasses.c`   | 1,140         | delete (decision 2)                                              |
| `crates/buffr-config/src/lib.rs`              | 1,008 / 939   | `validate`                                                       |
| `crates/buffr-bookmarks/src/lib.rs`           | 857 / 602     | `netscape` (the import format is a second job)                   |
| `crates/buffr-ui/src/lib.rs`                  | 630 / 274     | `palette` (`Palette` and colour maths outlive the drawing code)  |
| `crates/buffr-core/src/inhibit/mod.rs`        | 360 / 271     | `inhibit.rs`, `inhibit/worker.rs`, `inhibit/linux.rs`            |

No test file is past 3,000 lines.

Every other file read has one job and needs no split: `context_menu.rs`,
`single_instance.rs`, `paint_policy.rs`, `cli.rs` and
`windowing/other/event_loop.rs` in `buffr-app`; `view_source_scheme.rs`;
`engine.rs` (the trait must stay whole) and `internal_server.rs` in
`buffr-engine`; `tab_strip.rs`; `keymap.rs` (`DEFAULT_BINDINGS` is a table);
`hint.rs`; `buffr-history`; `wpe_subclass.rs`. The remaining files, all of 500
production lines or fewer, were skimmed and need nothing.

### What goes with crcbl

The owner's plan to replace winit, wgpu and what is built on them with crcbl is
in the backlog ([move to crcbl](../backlog/move-to-crcbl.md)). Do not split, cut
or rename these first:

- `apps/buffr-app/src/`: `render.rs`, `chrome_paint.rs`, `paint_policy.rs`,
  `cef_translate.rs` and `windowing/`.
- `loading_anim.rs`: only `paint` goes. `new_splash`, `splash_art_html` and
  `splash_frame_html` make the new-tab page's HTML and outlive crcbl.
- In `main.rs`: `paint_chrome*`, the CEF child rectangle and hit-test methods,
  wheel momentum and swipe handling inside `AppState`, `paint_popup_window`,
  `handle_popup_window_event` and the occlusion methods.
- In `event_loop.rs`: `window_event`, and in `about_to_wait` the popup window
  drains (create, which builds a `Toplevel` and a `Renderer`, then close,
  address and title), the CEF resize debounces for the main window and popups,
  the resize-paint watchdog, the skipped-frame retry and the deadline code.
- The tests of these in `main.rs`'s `mod tests`: most of it tests
  `paint_policy`, `cef_translate` and `chrome_paint` (92 of its 114 tests,
  counted by the functions each calls). They stay where they are and move with
  their subjects when crcbl rewrites them.
- The widget drawing in `buffr-ui`, which uses fontdue (`font.rs` and each
  `paint` method).
- `buffr-modal`'s `winit_adapter`, `bridge_adapter` and `wayr_adapter`, and
  `apps/buffr-poc`.

### `buffr-webkit`

It is outside the workspace and no CI job compiles it: 11,085 tracked lines,
lockfile left out. The browser does not use it: `buffr-app` builds only the
`cef` backend, and the one user of the crate is `apps/buffr-poc`, which crcbl
removes. It also holds 98 of the 105 `unsafe` blocks that have no safety
comment. The plan is to delete both (decision 2). **If the owner waits, the
crate stays untouched:** this plan splits, renames and fixes nothing in it.

## Module map

Each name below is what the module owns.

- **`buffr-app` `main.rs`.** `AppState` stays in the crate root; each module has
  its own `impl AppState` block.
  - `profile`: `restrict_dir`, `ensure_profile_data_dir`, `resolve_paths`,
    `clear_dir_path`, `run_clear_on_exit`, `clear_dir`, `clear_cookies`.
  - `e2e_keys`: `parse_e2e_key`, `spawn_e2e_key_driver`.
  - `new_tab`: `render_new_tab_html`, `html_escape`.
  - `swipe`: `scroll_swipe_delta`, `SwipeDetector`.
  - `actions`: `dispatch_action`, `arm_pinned_close`,
    `close_active_tab_or_exit`, `resolve_pinned_close`,
    `check_cross_engine_nav`, `routed_open_tab_background`.
  - `session` (exists): `save_session_now`, `mark_session_dirty`,
    `open_pending_tabs`, `is_startup_navigation_safe`,
    `register_favicon_prefill`.
  - `tabs`: `refresh_tab_strip`, `refresh_title`, `title_for`,
    `pump_favicon_updates`, `on_tab_switch`.
  - `find`: `open_find`, `dispatch_find`, `pump_find_results`,
    `maybe_dispatch_find_smoke`, `maybe_dispatch_find_live`.
  - `overlay`: `OverlayState`, `open_command_line`, `open_omnibar`,
    `close_overlay`, `refresh_overlay_suggestions`, `command_suggestions`,
    `omnibar_suggestions`, `overlay_handle_key`, `confirm_overlay`,
    `dispatch_command`, `apply_set`, `dispatch_omnibar`, `omnibar_prefill`.
  - `hint_mode`: `hint_mode_handle_key`, `handle_hint_action`, `exit_hint_mode`.
  - `insert_mode`: `EditFocus`, `drain_edit_focus_events`,
    `expire_pending_blur`, `wayr_key_to_planned`, `edit_mode_handle_key`,
    `insert_text_via_exec`.
  - `prompts`: `sync_permissions_prompt`, `clear_permissions_prompt`,
    `resolve_permission`, `confirm_handle_key`, `permissions_handle_key`.

  The moves take about 2,550 lines and cutting `main` about 700. About 2,800
  lines stay, of which about 1,200 are paint and popup code that crcbl replaces
  (decision 1).

- **`event_loop.rs`.** `key_router`: `handle_key_event`. `engines`: the engine
  registry construction in `resumed`. `tick`: the steps of `about_to_wait` that
  outlive crcbl.
- **`host.rs`.** About 1,200 production lines stay.
  - `engine`: the whole `impl BrowserEngine for BrowserHost`.
  - `tabs`: `mint_id`, `open_tab`, `open_tab_background`, `open_tab_at`,
    `create_browser`, `reopen_closed_tab`, `closed_stack_len`,
    `set_active_index`, `select_tab`, `next_tab`, `prev_tab`, `close_active`,
    `close_tab`, `close_index`, `move_tab`, `duplicate_active`,
    `toggle_pin_active`, `set_pinned`, `enforce_pinned_ordering`, `tab_count`,
    `pinned_count`, `active_tab`, `tabs_summary`, `active_index`, `summarize`,
    `navigate`, `pump_address_changes`, `active_tab_live_url`,
    `active_tab_cef_url`.
  - `popup`: every `popup_*` method, `with_popup_host`, `with_popup_browser`.
  - `input`: `osr_mouse_*`, `osr_key_event`, `osr_focus`, `ime_*`,
    `utf16_selection_range`, `byte_offset_to_utf16`.
  - `view`: `osr_frame`, `osr_view`, `set_osr_wake`, `osr_resize`,
    `notify_was_resized`, `resize`, `notify_screen_info_changed`,
    `set_device_scale`, `set_frame_rate`, `force_repaint_active`, `osr_sleep`,
    `osr_invalidate_view`.
  - `hint`: `hint_status`, `is_hint_mode`, `enter_hint_mode`,
    `pump_hint_events`, `feed_hint_key`, `backspace_hint`, `cancel_hint`,
    `run_hint_js`.
  - `page`: what acts on the loaded page. `run_js`, `run_main_frame_js`,
    `call_edit_fn`, `js_arg`, `json_string_literal`, `run_edit_*`,
    `with_focused_frame`, `frame_*`, `media_*` and their helpers,
    `run_media_probe`, `scroll_by`, the zoom methods and `current_domain`,
    `start_find`, `stop_find`, `find_step`, `start_download`,
    `show_dev_tools_at`.
  - Stays: the types, the URL helpers, construction, `permissions`,
    `cursor_state`, `favicon_sink`, `close_all_browsers`, `with_active*`,
    `dispatch`, `is_loading`, the clipboard methods, the audio methods and
    `drain_audio_events`, and `drain_context_menu_requests`.
- **`handlers.rs`.** `popup` (life span and request handlers), `load`, `display`
  (with console messages and the favicon callback), `download` (with
  `sanitise_filename`), `permission`, `context_menu`. `BuffrClient` and
  `FindHandler` stay.
- **`xtask`.** `fetch`: `fetch_cef`, `CEF_VERSION_PREFIX`, download, checksum
  and extraction. `bundle`: macOS bundle and DMG. `linux`: deb, rpm, tarball and
  PKGBUILD. `windows`: the MSI. `render`: cask and Scoop manifests. `files`: the
  copy and `which` helpers. `arch`: `host_platform`, `host_arch_token`, the
  `host_*_arch` functions and `macos_arch_suffix`. `testdir` (tests only): the
  `tempdir` helper and its `TempDir`. `main.rs` keeps dispatch, help,
  `workspace_root` and the build.
- **`apps/buffr`.** `unix` and `windows`, moved whole out of their inline
  modules. CLI, child lookup and `main` stay.
- **`ci.yml`.** `package.yml`, a reusable workflow, takes `linux-package`,
  `macos-package`, `windows-package`, `flatpak` and `snap`. The checks,
  `bundle-macos-cross` (it does not wait for `linux`), the publish jobs and
  `ci-result` stay.

## Long functions

| Function (file)              | Lines | Cut at                                                 | Slice |
| ---------------------------- | ----- | ------------------------------------------------------ | ----- |
| `main` (`buffr-app`)         | 868   | stores, session load, CEF init, sinks, run, shutdown   | 16    |
| `about_to_wait`              | 817   | each step that outlives crcbl                          | 17    |
| `dispatch_context_menu_item` | 465   | navigation, edit, link, image, page, media, tab items  | 18    |
| `validate` (config)          | 288   | one function per table                                 | 12    |
| `run_supervisor` (both)      | 254   | heartbeat setup; the restart decision, shared by both  | 19    |
| `resumed`                    | 237   | engine registry                                        | 17    |
| `dispatch_action`            | 225   | the engine swap it repeats from check_cross_engine_nav | 18    |
| `package_windows_msi`        | 162   | write source, stage files, find WiX, harvest, link     | 4     |
| `import_netscape`            | 145   | tokenise, insert                                       | 13    |
| `on_console_message`         | 139   | one function per sentinel channel                      | 7     |

Leave these:

- `window_event`, `paint_chrome_inner`, `Renderer::new`, `Renderer::frame`,
  `handle_popup_window_event` and `TabStrip::paint` go with crcbl.
- `BrowserHost::dispatch`, `create_browser` and `handle_key_event` are one match
  or one sequence.
- The rest over 120 lines (`AppState::new`, the build scripts,
  `edit_mode_handle_key`, `fetch_cef` and others) are field lists or one
  sequence each. Other drawing functions go with crcbl.

## Names

No config key, environment variable or test name needs a change. Every project
variable already starts with `BUFFR_`, and no test is named `test_…`.

| Old                                                     | New                         | Kind       | Users see it |
| ------------------------------------------------------- | --------------------------- | ---------- | ------------ |
| `--no-restore`                                          | `--no-restore-session`      | flag       | yes          |
| `--heartbeat-disable` (supervisor)                      | `--no-heartbeat`            | flag       | yes          |
| `--heartbeat-timeout` (supervisor)                      | `--heartbeat-timeout-secs`  | flag       | yes          |
| log targets `buffr_core::{handlers,host,audio,…}`       | `buffr_cef::…`              | log target | yes          |
| `CLOSED_STACK_CAP`                                      | `CLOSED_STACK_CAPACITY`     | constant   | no           |
| `PENDING_POPUP_ALLOC_CAP`                               | `…_CAPACITY`                | constant   | no           |
| `CONTEXT_MENU_REQUEST_QUEUE_CAP`                        | `…_CAPACITY`                | constant   | no           |
| `EDIT_EVENT_SINK_CAP`, `CMD_CAP`                        | `…_CAPACITY`                | constant   | no           |
| `MAX_BODY_BYTES`, `MAX_SOURCE_BYTES`                    | `…_MAX_BYTES`               | constant   | no           |
| `MAX_REQUEST_LINE_BYTES`, `MAX_HEADER_BYTES`            | `…_MAX_BYTES`               | constant   | no           |
| `MAX_CEF_ARCHIVE_BYTES`, `MAX_CEF_EXTRACTED_BYTES`      | `CEF_…_MAX_BYTES`           | constant   | no           |
| `CONSOLE_LOG_MAX_LEN`, `CONSOLE_SENTINEL_LOG_MAX_LEN`   | `…_MAX_BYTES`               | constant   | no           |
| `EDIT_FIELD_ID_MAX_LEN`, `EDIT_VALUE_MAX_LEN`           | `…_MAX_BYTES`               | constant   | no           |
| `MAX_FORWARD_URL_LEN`, `MAX_FORWARD_LINE_LEN`           | `FORWARD_…_MAX_BYTES`       | constant   | no           |
| `WINDOW_SECS` (both supervisors)                        | `CRASH_WINDOW_SECS`         | constant   | no           |
| `which_buffr`                                           | `find_on_path`              | function   | no           |
| `wayr_key_to_planned`                                   | `key_event_to_planned`      | function   | no           |
| `Capability::as_storage_key`, `HintAlphabet::as_string` | `to_storage_key`, `Display` | function   | no           |

- **The three flags.** An old spelling fails with clap's unknown-argument error,
  so nothing is silent. `buffr` forwards a flag it does not know to `buffr-app`,
  which raises it. For `--no-restore`, change `docs/site/multi-tab.md` and the
  comments in `main.rs` and `session.rs`. For the heartbeat flags, change
  `docs/site/dev.md`, `config.md` and `updates.md`, the supervisor tests and the
  [Windows UI hang item](../backlog/windows-ui-hang.md), which names
  `--heartbeat-disable`.
- **Log targets.** The code is in `buffr-cef` but logs as `buffr_core`. **This
  one is a trap:** a `RUST_LOG=buffr_core=debug` filter keeps working and
  silently stops showing those lines. Users change it to `buffr_cef=debug`, or
  to `buffr=debug`, which matches every target that starts with `buffr`. The
  same commit changes both commands under "Running" in `docs/site/dev.md`,
  `docs/site/macos-running.md`, `tests/e2e/run.sh`, `render.sh`, `omnibar.sh`
  and the comment in `tests/e2e/pages/e2e.js`.

All get a `Breaking` entry in `CHANGELOG.md`. No alias.

## Rust idiom

The counts leave out `buffr-webkit` and `buffr-poc`.

- **Shared lints are not adopted.** There is no `[workspace.lints]` and no
  member opts in.
- **`allow` instead of `expect`.** 45 attributes and no `#[expect]`
  (`git grep -E '^\s*#!?\[(cfg_attr\([^]]*, )?allow\('`). Most are
  `too_many_arguments` and `dead_code`. `handlers.rs` allows one for the whole
  module. `BuffrClient::new` wants a struct of sinks.
- **`unsafe` without a safety comment.** 7 of 51 `unsafe` blocks and impls,
  found by a script that looks back over the lines above each one: two
  `libc::_exit` calls in `buffr-app`, one `pre_exec` in `apps/buffr`, two in
  `handlers.rs` and two in `inhibit/macos.rs`. Some comments say `Safety:`
  rather than `SAFETY:`.
- **`String` as an error.** 25 lines name `Result<_, String>`
  (`git grep -E 'Result<[^;{=]*, String>'`), among them `Backend::load_library`
  and `initialize`, `HttpClient::get`, `Spawn::spawn` and `cef_initialize`. They
  become typed errors that keep their source.
- **Panics that need not be.** `generate_token` (`internal_server.rs`) expects
  the OS random source, the accept thread in `single_instance.rs` and the e2e
  key thread expect a spawn, and `context_menu.take().unwrap()` appears twice.
  Return the error, or use `let … else`. `generate_token`'s comment calls its
  panic intentional (no OS CSPRNG means a broken system), but the `getrandom`
  call can fail in a minimal container and then the browser does not start.
- **Types.** `EditFocus` is an `Option`. `permissions_prompt` with
  `permissions_prompt_id`, and `session_dirty` with `session_dirty_since`, are
  one `Option` each. The mouse-button modifier flags are bare numbers in two
  places. `FindHandler` uses `-1` for no browser. `EngineInstance::backend` is a
  `String` with one legal value (decision 4).
- **Paths as `String`.** `EngineInstance::data_dir`, and `build_command`'s
  `&PathBuf` parameter.
- **Home-made trait look-alikes.** `HintAlphabet::from_str` (it silences the
  lint that says so), `Transition::parse` and `as_str`, `DownloadStatus::parse`,
  `Decision::from_str`, and the hand-written `Display` and `Error` of
  `InhibitError`.
- **One value in two places.** `BUFFR_SCALE` is parsed at three sites.
  `MAX_LIVE_POPUPS` repeats `PENDING_POPUP_ALLOC_CAP`. The `_MS` constants in
  `main.rs` become `Duration`s.
- **Dead files.** `crates/buffr-core/assets/new_tab.html` is an unused copy of
  the one in `buffr-engine`.

## Slices

Three proofs are used below.

- **Move proof.** Move by script or line range. Compare old and new lines with a
  script: only `mod`, `use`, module docs, `impl` headers and their attributes,
  visibility, braces, formatter wraps and references the move broke may differ.
  List test names before and after. The reviewer reruns the comparison after
  showing that it catches a planted change.
- **Cut proof.** The reviewer puts the pieces back and compares them with the
  old function.
- **Gate.** The pre-push commands in `AGENTS.md`, under "This project".

Every slice passes the gate. Each moved file and each cut is its own commit, and
re-exports keep the old paths. New module files are `x.rs` beside `x/`;
`windowing/mod.rs` goes with crcbl and stays.

### Deletion

1. **Delete `buffr-webkit` and `buffr-poc`** (only if decision 2 says so; first,
   so that later slices do not carry it). With them go:
   - the `exclude` entries in the root `Cargo.toml`;
   - `BackendOpenOptions::prefer_native` and `wayland_handles`,
     `WaylandNativeHandles`, `is_using_native_compositing` and its
     `BUFFR_WEBKIT_NATIVE` path in `main.rs` and `render.rs`;
   - the mentions in `README.md`, `docs/site/dev.md`, `docs/site/config.md`,
     `config.example.toml`, `AGENTS.md` and the `buffr-engine` docs;
   - the comments that cite WebKit in `main.rs`, `paint_policy.rs`,
     `engine_router.rs` (`buffr-app`) and `edit.rs` (`buffr-core`). `main` gives
     WPE WebKit as the reason for `_exit(0)`: it needs a new reason, found by
     checking a clean shutdown without it on Linux and macOS;
   - [the crate's backlog item](../backlog/webkit-crate.md). Items that also
     mention the crate are edited, not deleted:
     [lockfiles](../backlog/stale-lockfiles.md),
     [crcbl](../backlog/move-to-crcbl.md),
     [stale docs](../backlog/stale-docs-and-comments.md),
     [coverage gaps](../backlog/review-coverage-gaps.md) and
     [the plan's decisions](../backlog/refactor-plan-decisions.md).

   A `Removed` entry in `CHANGELOG.md`. Proof: the gate, and
   `git grep -i webkit -- . ':!CHANGELOG.md' ':!docs/plan'` in which only sample
   engine IDs and DOM names are left. Keep: painting for `cef`.

### Moves

2. **`inhibit`.** `mod.rs` to `inhibit.rs`, then `worker.rs` and `linux.rs`,
   with the comments in `linux/wayland.rs` and `windows.rs` that name
   `inhibit/mod.rs`. Proof: move. Keep: the macOS and Windows arms, which only
   CI compiles.
3. **`xtask` `fetch.rs`.** Point all eight `hashFiles('xtask/src/main.rs')` keys
   in `ci.yml` at `xtask/src/fetch.rs`, and update `AGENTS.md` and
   `docs/site/dev.md`, in the same commit. `testdir` moves here too, since the
   fetch tests call `tempdir()`. Proof: move, and `grep hashFiles`; **a green
   `workflow_dispatch` run on the branch before it lands**, since only the
   packaging jobs run `fetch-cef --target`. Keep: the CEF cache must still
   change with `CEF_VERSION_PREFIX`.
4. **The rest of `xtask`.** `bundle`, `linux`, `windows`, `render`, `files`,
   `arch`, each with its tests, and `docs/site/packaging.md`, which names
   `LinuxVariant::parse` in `main.rs`. Then cut `package_windows_msi`. Proof:
   move, then cut; **a green `workflow_dispatch` run on the branch before it
   lands**, which runs the packaging jobs. Keep: package output.
5. **`apps/buffr`.** `unix.rs` and `windows.rs`, tests with them. Proof: move.
   Keep: Windows code gets clippy in CI and no tests.
6. **`host.rs`.** The seven modules, after
   [the tab title fix](../backlog/tab-titles-and-progress.md). Proof: move.
   Keep: one `impl BrowserEngine` block, moved whole; unit tests go with their
   subjects, and those of the URL helpers stay.
7. **`handlers.rs`.** The six modules, then cut `on_console_message`. Proof:
   move, then cut. Keep: the explicit log targets, and the names that the
   `wrap_*!` macros generate.
8. **`main.rs` free functions.** `profile`, `e2e_keys`, `new_tab`, `swipe`,
   tests with them. Proof: move. Keep: the e2e suites.
9. **`main.rs` state, first part.** `actions`, `tabs`, the `session` methods.
   Proof: move. Keep: session restore and the smoke test.
10. **`main.rs` state, second part.** `find`, `overlay`, `hint_mode`. Proof:
    move. Keep: `tests/e2e/omnibar.sh`.
11. **`main.rs` state, third part.** `insert_mode`, `prompts`. Then, in a commit
    of its own, replace the `crate::*` globs in `event_loop.rs` and
    `context_menu.rs`. Proof: move; the build. Keep: the edit-mode e2e suite.
12. **Config `validate.rs`,** then cut `validate` per table. Proof: move, then
    cut and its tests. Keep: the `buffr_config::validate` path, which a fuzz
    target calls.
13. **Bookmarks `netscape.rs`,** then cut `import_netscape`. Proof: move, then
    cut and its tests. Keep: `import_netscape` on `Bookmarks`.
14. **`buffr-ui` `palette.rs`,** with `docs/site/accessibility.md`, which places
    `Palette` in `lib.rs`. Proof: move. Keep: the re-exports.
15. **`package.yml`.** Repeat `CARGO_TERM_COLOR`, `CARGO_INCREMENTAL` and
    `RUSTFLAGS` in it, since a called workflow does not inherit them, and copy
    no `concurrency` block. In `ci-result`'s `needs` and `allow-skipped`, and in
    the publish job's `needs`, the call job replaces the five moved names.
    Proof: **a green `workflow_dispatch` run on the branch before it lands**,
    with the same artifact names as the run before. Keep: branch protection,
    since check names change.

### Cuts

16. **`main`** into steps, then move the steps to `startup.rs` in a second
    commit. Proof: cut, then move. Keep: the order of CEF start-up and shutdown,
    and the config watcher (`_watcher`), which must live until the event loop
    ends or hot reload stops.
17. **`event_loop.rs`.** Move `key_router.rs`; cut the surviving steps of
    `about_to_wait` into methods and move them to `tick.rs`; move the engine
    registry out of `resumed` into `engines.rs`. Proof: move, cut, move. Keep:
    the order of the tick steps.
18. **`dispatch_context_menu_item`** by item group; `dispatch_action` shares the
    engine swap with `check_cross_engine_nav`. The second is not a pure cut:
    test the swap first. Keep: `:engine`.
19. **`run_supervisor`,** after the Windows variables fix
    ([supervisor and pipes](../backlog/windows-supervisor-and-pipes.md)). The
    restart decision and the shared constants into `supervisor.rs`. This is not
    a pure cut: the two platforms log different shutdown texts and give
    different advice, so the shared code takes the text as a parameter. Proof:
    the supervisor tests. Keep: each platform's messages.

### Renames

20. **`--no-restore-session`.** Proof: a CLI test for the new flag and the
    refused old one. Keep: `--private` still skips the restore.
21. **Supervisor flags.** `--no-heartbeat` and `--heartbeat-timeout-secs`.
    Proof: the supervisor tests with the new spellings, and a test on
    `buffr-cli`'s parser that refuses an old flag, since the supervisor tests'
    stub children accept any argument. Change `restart_on_crash_windows.rs` by
    hand: it passes both old flags, and CI never runs it.
22. **Log targets.** Proof: the e2e suites pass with the new filter, and no
    `buffr_core::` target remains in `buffr-cef`.
23. **Constants and functions.** One commit per family. Proof: the gate, and a
    `git grep` of each old name over the whole tree, `fuzz` included. Keep: its
    own `CHANGELOG.md` entry for a public item.

### Idiom

24. **Shared lints,** one crate per commit, `buffr-app` last. Proof: clippy with
    `-D warnings`, both feature sets. Keep: behaviour.
25. **Typed errors** for the `String` results. Proof: tests on each error path.
    Keep: the messages users see.
26. **Types and paths,** without the backend. One commit each. Proof: a test per
    changed state, seen to fail without the change. Keep: config files that load
    today.
27. **Engine backend as an enum** (only if decision 4 says (a)). First stop a
    failed load from dropping the whole config. Proof: a test that an unknown
    backend keeps the keymap and `clear_on_exit`.
28. **Avoidable panics.** Proof: a test for each error path.
29. **`allow` to `expect`.** Proof: clippy on all three platforms in CI.
30. **Safety comments.** Proof: the script's count is zero.
31. **Trait impls** in place of the look-alikes. Proof: their tests.
32. **Repeated values and dead files.** `BUFFR_SCALE`, the popup cap, the `_MS`
    constants, and `new_tab.html`. Proof: the build and tests.

## What breaks silently here

- **CEF cache keys** in `ci.yml` hash `xtask/src/main.rs`. After slice 3 an
  unchanged key would keep restoring the old CEF, and `fetch-cef` skips a
  populated directory.
- **Code CI never compiles:** `buffr-modal`'s `winit` and `wayr` features,
  `fuzz` (scheduled only), and `buffr-webkit` and `buffr-poc` while they exist.
  A rename of a public item they use stays green.
- **`restart_on_crash_windows.rs`** runs nowhere: CI's Windows job has no test
  step.
- **A forgotten `mod` line** drops that module's tests and the run stays green.
- **Log filters.** Explicit targets do not follow a move. Default targets do:
  prefix filters such as `buffr_app=debug` still match, exact ones do not.
- **A called workflow** drops the caller's `env`.
- **A guard value** such as `_watcher` that a cut drops early.
- **Docs that name files:** the code map in `docs/site/dev.md`,
  `docs/site/hint-mode.md`, `updates.md`, `packaging.md`, `accessibility.md`,
  the project section of `AGENTS.md` and the `inhibit` comments. Nothing checks
  them.
- **`cfg` attributes** on the inline `unix` and `windows` modules must go with
  the `mod` lines.

`include_str!` paths that a move breaks fail the build. No test reads a source
file by path, and no workflow lists tracked files.

## Checks

Per slice: the gate. CI alone proves Windows and macOS (clippy and a smoke test,
no tests). The packaging jobs run on pushes to `main`, tags and
`workflow_dispatch` on any branch, not on pull requests; slices 3, 4 and 15 need
a green dispatch run before they land. The publish jobs run only on a tag.

## Order against other work

- **No other plan exists.**
- **Open pull requests** #257 (`nix`) and #258 (`rusqlite`) change manifests and
  the lockfile only. Either order works.
- **Bugs in the backlog:**
  [the tab title fix](../backlog/tab-titles-and-progress.md) lands before slice
  6, and the [Windows variables fix](../backlog/windows-supervisor-and-pipes.md)
  before slice 19.
- **crcbl** is not started. This plan goes first and leaves what crcbl replaces.
  If crcbl starts first, slices 9 to 11, 16 and 17 are re-read against it.
- **[Scope PR CI runs](../backlog/scope-pr-ci-runs.md)** also edits `ci.yml`. Do
  slice 15 first.
- **[Stale docs and comments](../backlog/stale-docs-and-comments.md)** is
  separate. A move fixes only the references it makes wrong.

## Left alone

- Everything under "What goes with crcbl".
- `buffr-webkit`, if it is kept.
- The `buffr::context_menu`, `buffr::ui_path` and `buffr::resize_path` log
  targets (66 lines in `buffr-app`). They are channels picked by name, and
  renaming them would silently break a filter in the same way.
  `RUST_LOG=buffr=debug` shows them; `buffr_app=debug` does not.
- `buffr-view-source`'s own `html_escape`: sharing it would pull `buffr-core`
  into a small crate for ten lines.
- `read_ppm`, repeated in the two e2e check scripts.
- `privacy.enable_telemetry`: `enabled` is used elsewhere, but no rule is broken
  and a rename would break config files.

## Decisions for the owner

1. **Paint and popup code in `main.rs`.** (a) Leave it for crcbl; the file stays
   over the limit until then. (b) Move about 1,200 lines to `frame.rs` and
   `popup.rs` now. **Recommended: (a).** crcbl rewrites them.
2. **`buffr-webkit`.** (a) Delete it with `buffr-poc` (slice 1). Nothing shipped
   uses it, no CI job compiles it, it holds most of the undocumented `unsafe`,
   crcbl removes `buffr-poc` anyway, and git keeps it. It also settles the crcbl
   entry's question about its subsurface. (b) Wait, and leave it untouched.
   Slices 23, 25 and 26 change what it compiles against, so it would break
   unseen unless a Linux job builds it. **Recommended: (a).**
3. **`ci.yml`.** (a) Move the packaging jobs to `package.yml`. (b) Leave it as a
   list of jobs. **Recommended: (a).** A dispatch run proves it before it lands.
   The publish jobs stay put.
4. **`EngineInstance::backend`.** (a) An enum: an unknown backend becomes a
   config error. The cost: when the config fails to load, `main` warns and uses
   `Config::default()`, so one unknown backend drops the whole config, keymap
   and `privacy.clear_on_exit` included. (b) Keep the string and the warning
   that skips only that engine. **Recommended: (b).**
