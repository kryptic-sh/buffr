# buffr-webkit is unbuilt and has known bugs

2026-07-14

`crates/buffr-webkit` is outside the workspace, no CI job compiles it, and the
browser does not use it; its one user is `apps/buffr-poc`. Question 2 of the
[refactor plan](../plan/refactor.md) is whether to delete both, which closes all
of this. All found by reading.

- **Undefined behaviour: the popup queue is cast to the wrong type.**
  `TabEntry::new` hands `Arc::into_raw` of a `PopupQueue`, whose items are
  `PopupTarget`, to the `create` signal; `on_create` and `drop_popup_queue_arc`
  cast it to `Mutex<VecDeque<String>>`. So `window.open` or `target="_blank"`
  pushes a `String` into the queue. Cast to the queue's own type and push a
  `PopupTarget` with its focus.
- **Script-message handlers trust any frame.** `on_favicon_script_message`
  fetches whatever URL is posted, on a new thread, with no timeout and no scheme
  or host check (only a size cap), so a page can make buffr request private
  addresses. `buffrClipboard` sets the system clipboard from any message, with
  no gesture.
- **LOW: `move_tab` lands a rightward move one short**, so `MoveTabRight` does
  nothing: `insert_at = to - 1` in `runtime.rs`, twice, where the trait means
  `to` as the final position.
- **LOW: edit events could cross engines** if the app ever wires this backend
  in, so a background tab could put the active one in Insert mode and take its
  keystrokes: webkit tags them with `TabId`, CEF with `browser.identifier()`,
  both `i32`s from 1, and `drain_edit_focus_events` compares only the number.
  Namespace it by engine.
- External schemes run `xdg-open` on a user gesture with no confirmation prompt,
  as Chromium would show (`on_decide_policy`); the backend has no prompt channel
  to the app.
- `set_newtab_html_provider` and its field are write-only (`engine.rs`).
- `WaylandNativeHandles` (`buffr-engine` `types.rs`) is `unsafe impl Send` and
  `Sync` over raw pointers, with a lifetime invariant that is documented and
  enforced nowhere; only this crate consumes it.
- Its `Cargo.toml` and `buffr-poc`'s set `homepage = "https://kryptic.sh"`, not
  the workspace's.
- The 2026-08-04 fixes (W2, W8, L19) were checked against headers and by grep
  and have never been compiled. The FFI, worker and `wpe_subclass` code was not
  audited.

If the crate stays: a Linux job that builds it would keep it honest
(`wpewebkit-2.0`; it built and passed clippy and tests locally on 2026-08-01).
