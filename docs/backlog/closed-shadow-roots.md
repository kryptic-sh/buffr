# Edit mode does not see closed shadow roots

2026-08-02

Focusing a text field inside `attachShadow({mode: 'closed'})` does not enter
Insert mode. Open, nested and `delegatesFocus` roots work: `focusin` retargets
to the host and `composedPath()[0]` recovers the real node (`deepTarget` in
`crates/buffr-core/assets/edit.js`). A closed root is opaque by design, and
Chromium's own autofill has the same blind spot.
`tests/e2e/pages/shadow_closed.html` expects `normal`, so the gap is pinned;
flip it to `insert` when this is fixed.

The only real fix records roots as they are created, with a script that runs at
document start, before the page's own. The options:

1. A `CefRenderProcessHandler` in `buffr-helper` whose `OnContextCreated`
   patches `Element.prototype.attachShadow` and keeps a table of closed roots.
   Complete, but a new process-boundary component: the helper has no CEF handler
   at all, and the table has to reach the browser process.
2. Leave it, and say in the docs which kind of shadow DOM is supported. Closed
   roots are rare outside deliberately encapsulated widgets.

Recommendation (not an answer): 2, since `buffr-helper` has no CEF handler, so 1
adds a process boundary for widgets that chose to be closed.
