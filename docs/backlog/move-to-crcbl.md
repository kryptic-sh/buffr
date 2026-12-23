# Move windowing and rendering to crcbl

2026-12-22

The owner's call: move the whole windowing and rendering stack to crcbl. crcbl
replaces winit, wgpu and everything buffr builds on them, not only the parked
wayr code. **Backlog only: not started, do not start without the owner.**

In scope:

- **Windowing and input:** winit in `buffr-app` (window, cursor and keyboard
  handling under `windowing/`, which the event loop in `event_loop.rs` drives),
  `buffr-modal`'s `winit` and `bridge` adapters, and `raw-window-handle`.
- **Rendering:** the wgpu surface, device and draw path in `buffr-app`'s
  `render.rs`, which puts CEF's off-screen frames and buffr's chrome on screen;
  the chrome painting that feeds it (`chrome_paint.rs`, `paint_policy.rs`,
  `loading_anim.rs`), plus `pollster`; and `buffr-ui`'s fontdue text rendering.
- **wayr leftovers** (buffr went back to winit in `c0248c0`, and no other
  kryptic-sh crate depends on wayr): `buffr-modal`'s optional `wayr` feature and
  `wayr_adapter` module (no CI job compiles it) and its `wayr = "0.2"`
  dependency, `apps/buffr-poc`, the exclude comment in the root `Cargo.toml`
  that names wayr, and the `wayr_key_to_planned` name.

**wayr's yank waits on this.** wayr is retired and its repository archived, with
a final 0.2.2 that carries the notice. Every wayr version on crates.io is to be
yanked once `buffr-modal`'s `wayr = "0.2"` dependency is gone: Cargo locks
optional dependencies too, so yanking first would make buffr's `cargo update`
fail.

Not checked: what crcbl offers for each piece (windows, input, surfaces, text),
whether CEF's off-screen frames and `buffr-webkit`'s subsurface fit its model,
and its platform coverage against buffr's Linux, macOS and Windows builds. Size
that before planning phases.
