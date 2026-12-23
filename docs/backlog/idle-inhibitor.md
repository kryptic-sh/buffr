# The idle inhibitor can release or keep the screen lock wrongly

2026-08-05

Found by reading.

- **MEDIUM: background-tab video lets the screen lock.** The inhibitor is
  documented as covering video in any tab, but `run_media_probe`
  (`crates/buffr-cef/src/host.rs`) injects into the active tab only, and the app
  runs it on the active engine while the window is occluded. Tab A plays a
  video, switch to a blank tab B and cover the window: B's probe reports
  `video: false`, the inhibitor is released and the screen locks while A still
  plays.
- **A worker stuck while holding the inhibitor keeps the screen unlocked.**
  `WorkerInhibitor` (`crates/buffr-core/src/inhibit/mod.rs`) drops commands when
  the worker's channel is full, and only the worker clears `active`, so
  `release` has no effect until the process exits. Its comments cover a dropped
  command healing itself, not this case. It was noted as a cost of never
  blocking the UI thread; no record says the owner accepted it.
