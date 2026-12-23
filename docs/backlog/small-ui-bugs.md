# Small chrome and edit-mode bugs

2026-08-06

All found by reading, none reproduced.

- **Stale edit focus after a tab round trip.** While tab B is active, tab A's
  `Focus` and `Blur` events are dropped and nothing resyncs on the switch, so
  returning to A can show Insert mode for a field the page has since blurred.
  The next real focus heals it.
- **LOW: the input bar's scroll window is sized from the start of the buffer.**
  `InputBar::paint_at` (`crates/buffr-ui/src/input_bar.rs`) counts the chars
  that fit from char 0 and applies that count to the scrolled slice. When the
  tail holds wider glyphs than the head (CJK typed after an ASCII URL), the text
  runs past the popup's right border. Count backwards from the cursor when
  scrolling.
- **`theme.high_contrast` skips the prompts and the omnibar.** Theme colours
  never reach the prompts or the omnibar: `ConfirmPrompt` and
  `PermissionsPrompt` use fixed `COLOUR_*` constants, and `InputBar` has its own
  `Palette`, which the app never sets. It needs the wiring that theme hot-apply
  needs.
