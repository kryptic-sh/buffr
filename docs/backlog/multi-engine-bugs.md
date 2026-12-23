# Multi-engine configs lose or misroute things

2026-08-05

Only with more than one `[[engines.instances]]`. Found by reading; `cef` is the
only backend, so check each with two `cef` instances.

- **MEDIUM: session restore pins and prefills on the wrong engine.**
  `open_pending_tabs` (`apps/buffr-app/src/main.rs`) takes `host` from the
  active engine, but opens later tabs with `routed_open_tab_background`, on
  whichever engine the URL routes to. `set_pinned` and the favicon prefill then
  run against `host`, with another engine's `TabId` and the wrong `browser_id`,
  and the tab is not in the strip.
- **LOW-MEDIUM: a session save keeps only the active engine's tabs.**
  `save_session_now` reads `tabs_summary()` from the active engine, so every
  restart loses the others.
- **Popups of a second engine get no window.** `resumed`
  (`apps/buffr-app/src/event_loop.rs`) takes `popup_create_sink` and
  `popup_close_sink` from the first instance only, and its comment says the
  sinks are shared, but each `BrowserHost` makes its own. Popup input, resize,
  close, URL and title also go to `active_engine_dyn`, so after `:engine` they
  reach the wrong host.
