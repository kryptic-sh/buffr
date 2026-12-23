# Work done on every tick, keystroke or request

2026-08-05

Performance, from reading; nothing measured.

- **The tab strip is resynced every tick, changed or not.** `refresh_tab_strip`
  and the favicon pump (`apps/buffr-app/src/main.rs`) lock and clone every tab's
  strings, build two `HashSet`s and deep-compare. A tab generation counter,
  bumped on any tab change, would skip the idle ticks.
- **The pointer path counts pinned tabs on every move** (`hit_test_tab_strip`,
  which also locks the download-notice queue). Cache both; the counter above
  covers it.
- **`tick_splash_js_push` reads the live URL every tick off the new-tab page**
  (three locks and a clone). Drive it from address changes and tab switches, or
  poll every 500 ms.
- **Each Insert-mode keystroke sends the whole field value** through
  `console.log` (`onInput` in `edit.js`, which does not know the
  `EDIT_VALUE_MAX_LEN` that Rust drops it above), and `parse_payload` parses it
  twice. Parse once with a tagged enum; coalescing or deltas are a further
  option.
- **`__buffrHintFilter` rebuilds every matching hint's DOM** on each hint key
  (`hint.js`). Skip overlays that would not change.
- **The OSR paint path takes `popup_frames` per call** (`is_registered_popup` in
  `osr.rs`), about three locks and two `Arc` clones a paint with no popup open.
  A "main confirmed" flag would skip them.
- **Session restore reads the whole tab list per restored tab** for one
  `browser_id` (`open_pending_tabs`). Look it up by the `TabId` returned.
- **The internal server clones the route table per connection** and allocates
  per lookup (`internal_server.rs`). Per navigation, not per frame.
