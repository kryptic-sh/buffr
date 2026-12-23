# Behaviour nobody has seen running

2026-08-01

Implemented, and some unit-tested, but never exercised in a running browser.

- "View page source", including on a `buffr://` page, since `buffr-src:` lost
  `CORS_ENABLED | FETCH_ENABLED` and gained a scheme and host check.
- Popups, context menus and the pinned-close prompt on a real HiDPI screen: the
  hit tests are unit-tested at scale 1 and 2 only.
- Context-menu position at 2x. CEF's `request.x` and `request.y` are used raw in
  `to_overlay`, whose comment says CEF sends doubled values there.
- `edit.js` rewiring on a soft navigation (a heavy single-page app). The
  teardown assumes CEF fires main-frame `on_load_end` again for one document.
- `<Esc>` leaving Insert mode back to the mode it was entered from, with nothing
  focused (the keymap half is tested, the event-loop wiring is not).
- A permission prompt withdrawn because its tab navigated away:
  `sync_permissions_prompt`'s replace branch and `ResolveTarget::Stale`.
- The three call sites of `popup_cef_rect_pure`: its own tests stay green if one
  goes back to the full window height, so only looking would tell.
- Closing a popup that has a `beforeunload` handler. `popup_close` uses
  `close_browser(0)`, so it may stall and leave the window and sinks until exit.
- A stashed closed tab playing WebAudio only: `pause_media.js` pauses `<video>`
  and `<audio>` elements. Whether a muted CEF browser still reports the audio
  stream stopping, which clears the indicator, is unknown.
- The macOS idle inhibitor: its constants were transcribed from headers, not
  checked against an SDK.
