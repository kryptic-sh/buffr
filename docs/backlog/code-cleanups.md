# Small code cleanups

2026-08-05

None changes what a user sees. The ones in `chrome_paint.rs` and the status line
wait for [crcbl](move-to-crcbl.md), which replaces that drawing code.

- `run_heartbeat_loop` is written twice in `apps/buffr-app/src/heartbeat.rs`
  (unix and windows), with the `Heartbeat` struct and `mark_alive`, `is_fatal`
  and `tick` beside it. One `<W: Write>` loop would do; only Windows CI compiles
  that arm.
- The two modal popup paint blocks in `chrome_paint.rs` (`ModalPanel`) repeat.
- The status line's right-hand cells repeat one build, measure, draw block
  (`buffr-ui` `lib.rs`).
- `run_check_for_updates` and `run_update_status` (`cli.rs`) differ in one call,
  and `omnibar_suggestions`' history and bookmark loops share their body.
- `Keymap::audit_default_bindings` takes a `_leader` it ignores, and its doc
  comment says it renders the resolved `<leader>` chord. Dropping the parameter
  also drops the note about it under "Leader key" in `docs/site/keymap.md`.
- Delete `buffr-modal`'s edit-mode layer: `EditSession` (`edit_mode.rs`), and
  `BuffrHost`, `BuffrEditIntent` and `BuffrBufferId` (`host.rs`), have no caller
  outside the crate (`main.rs`: "no Rust EditSession"). Drop the dependencies
  only they use, and fix the docs in `buffr-modal`'s `lib.rs` and `buffr-core`'s
  `edit.rs` that describe it. The crate is `publish = false` since `3fdaf97`,
  and its earlier versions on crates.io were yanked.
- `Capability::as_storage_key` (`buffr-permissions`) allocates even for unit
  variants; it runs once per prompt.
- `buffr_cef::new_tab` is a re-export kept as a compatibility shim; nothing
  imports it.
- The `osr` feature of `buffr-cef` and `buffr-core` gates no code. Dropping it
  also drops the extra clippy and build runs in `ci.yml` and `AGENTS.md`.
- `InputBar::cursor` (a char boundary) and `ContextMenuOverlay::selected` (in
  bounds) are `pub` fields with invariants nothing enforces.
- The `url.starts_with(NEW_TAB_URL)` gate in `tick_splash_js_push` makes the
  `==` beside it redundant and matches more than the page (cosmetic: page
  content cannot reach the scheme).
- Flagged only, documented as future surface: `MediaType::Canvas`, `File` and
  `Plugin`, and `CertState::Secure` and `Insecure`, are never constructed.
