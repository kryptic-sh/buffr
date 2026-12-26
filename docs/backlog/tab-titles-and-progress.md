# CEF tabs never get a title or load progress

2026-12-23

Released since v0.1.0: no release whose tag holds the source assigns these
fields (the tags v0.1.2 to v0.6.3 and v0.9.1 to v0.12.0 keep the crates in
submodules, not checked). `create_browser` (`crates/buffr-cef/src/host.rs`)
builds each `Tab` with `title: None`, `progress: 1.0` and `is_loading: false`,
and nothing in `buffr-cef` assigns them afterwards (first in `708ba1e`).
`on_title_change` sends popup titles to their window and writes other titles
only to history. So:

- the tab strip shows the URL instead of the title (`display_title` falls back);
- neither progress bar shows: the tab strip draws one per tab from
  `Tab::progress` (`refresh_tab_strip`, `tab_strip.rs`), and
  `Statusline::progress` is a second that nothing writes;
- `TabSummary::is_loading` is always false. The loading animation is separate
  and works from `loading_busy`.

The fix is small: follow the `address_sink` / `pump_address_changes` pattern for
`on_title_change`, `on_loading_progress_change` (in the `cef` crate, not
implemented here) and `on_loading_state_change` (implemented, but it ignores
which browser). Clear the title on navigation, and feed the status line's bar or
delete the field. Found by reading, not reproduced by running it. This goes
before the `host.rs` split in the [refactor plan](../plan/refactor.md).
