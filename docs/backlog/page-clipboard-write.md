# A page can overwrite the system clipboard

2026-08-05

MEDIUM, and the first security item to fix. `drain_edit_focus_events`
(`apps/buffr-app/src/main.rs`) passes an edit-bridge `Selection` event to
`clipboard_set_text` with no mode or gesture check, only that it came from the
active tab. A hostile page can send one at any time: the page nonce is readable
by the top frame ([security notes](../security.md)), so
`console.log('__buffr_edit__:<nonce>:' + JSON.stringify({type:'selection', value:'https://evil.example/'}))`
replaces the clipboard, and a later paste lands the page's text in a terminal or
form. `window.__buffrEmitSelection` (`crates/buffr-core/assets/edit.js`) is also
a global the page can call.

The fix is to write the clipboard only for a yank the user made: gate on Visual
mode or a recent key or click.
