# Chrome text is looked up and walked twice

2026-08-05

Performance, from reading; nothing measured. crcbl replaces this drawing code
([move to crcbl](move-to-crcbl.md)).

- **A mutex lock per glyph, twice per char, every chrome frame.** `glyph_entry`
  (`crates/buffr-ui/src/font.rs`) locks the cache and clones an `Arc` per glyph,
  and every path measures then draws. A 20-tab strip with 30-char titles is
  about 1,200 locked lookups a frame (estimate). Only the paint thread uses the
  cache: use a `thread_local!`, or lock once per text run.
- **Measure, then draw again.** `truncate_to_width` then `draw_text` in the
  status line and tab strip; the input bar walks its buffer about four times a
  keystroke. One pass that measures as it draws would do, or cache the truncated
  string by `(title, max_px)`.
- **Small per-frame allocations:** the `format!` cells in the status line, a
  `String` from `pinned_glyph` per pinned tab and from the engine badge label.
