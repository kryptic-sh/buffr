# Edit mode does not work inside iframes

2026-08-02

Clicking a text field inside any `iframe` never enters Insert mode, so embedded
comment boxes, payment frames, search widgets and cross-origin login forms take
no text. `on_load_end` (`crates/buffr-cef/src/handlers.rs`) returns early for
subframes on purpose: a third-party frame that got the nonce could forge edit
events for the top frame, `selection` among them, which feeds yank-to-clipboard.
`tests/e2e/pages/iframe_same_origin.html` and `iframe_srcdoc.html` reproduce it
and are left out of the e2e expectations until this is decided.

The options, cheapest first:

1. Leave it, and document the limit.
2. A nonce per frame, with Rust tracking which frame each belongs to. A frame
   can then forge only events about itself and cannot impersonate the top frame
   or reach `selection`. Most work; closest to correct.
3. Inject into same-origin subframes only. Cheap, and misses the cross-origin
   cases that matter most (payments, third-party login).
4. Give subframes a nonce that Rust accepts for `focus`, `blur` and `mutate` but
   never for `selection`. A narrower blast radius than 2, with less bookkeeping.

Whichever it is, the two iframe pages then go into the e2e expectations.

Recommendation (not an answer): 4, since `selection` is the one edit event that
writes outside the page (`drain_edit_focus_events` puts it on the clipboard).
The cost: a third-party frame can still send `focus`, which puts the browser in
Insert mode, the keystroke capture the [security notes](../security.md)
describe.
