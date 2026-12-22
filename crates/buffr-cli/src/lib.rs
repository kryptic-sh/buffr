//! The browser's command line: the arguments `buffr-app` parses.
//!
//! The `buffr` supervisor forwards them to it, and reads them from here to
//! describe them in its completions and man page. So this crate depends on
//! clap alone: nothing here may need CEF.

use clap::Parser;
use std::path::PathBuf;

/// The `buffr` wordmark: the `--help` banner and the loading animation.
///
/// Regenerate with:
///
/// ```sh
/// figlet -f "ANSI Regular" buffr > crates/buffr-cli/src/art.txt
/// ```
pub const ART: &str = include_str!("art.txt");

/// The banner `buffr-app --help` opens with.
const LONG_ABOUT: &str = concat!(
    "\n",
    include_str!("art.txt"),
    "\nGPU-accelerated CEF web browser · v",
    env!("CARGO_PKG_VERSION"),
);

#[derive(Parser, Debug)]
#[command(name = "buffr-app", version, about = "GPU-accelerated CEF web browser", long_about = LONG_ABOUT)]
pub struct Cli {
    /// Print resolved config (TOML) to stdout and exit.
    #[arg(long)]
    pub print_config: bool,
    /// Validate the config file and exit non-zero on failure.
    #[arg(long)]
    pub check_config: bool,
    /// Override config file path (default: XDG location).
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,
    /// Override `general.homepage` for this run.
    #[arg(long, value_name = "URL")]
    pub homepage: Option<String>,
    /// Import bookmarks from a Netscape Bookmark File (HTML). Runs
    /// without launching CEF; prints the import count to stdout.
    #[arg(long, value_name = "PATH")]
    pub import_bookmarks: Option<PathBuf>,
    /// Print every bookmark to stdout and exit. Debug aid until UI lands.
    #[arg(long)]
    pub list_bookmarks: bool,
    /// Print every bookmark tag (sorted) to stdout and exit.
    #[arg(long)]
    pub list_bookmarks_tags: bool,
    /// Print every download (most-recent first) to stdout and exit.
    /// Debug aid until the downloads pane lands (Phase 5b chrome).
    #[arg(long)]
    pub list_downloads: bool,
    /// Delete every `Completed` download row (keeps Failed/Canceled).
    /// Prints the count removed.
    #[arg(long)]
    pub clear_completed_downloads: bool,
    /// Print every persisted zoom override (`<domain>\t<level>`) and
    /// exit. Debug aid until UI lands.
    #[arg(long)]
    pub list_zoom: bool,
    /// Wipe the per-site zoom store. Prints the count of rows removed.
    #[arg(long)]
    pub clear_zoom: bool,
    /// Run in private mode: every store is in-memory, the CEF cache
    /// lives in a tempdir under `$TMPDIR/buffr-private-<pid>` that is
    /// deleted on shutdown. Nothing persists across restarts.
    ///
    /// This is single-window incognito — there is no IPC isolation
    /// from other buffr processes; full-process compartmentalisation
    /// (Tor-Browser-grade) is out of scope for Phase 5.
    #[arg(long)]
    pub private: bool,
    /// Smoke-test flag for Phase 3 find-in-page wiring. After the
    /// browser is created and the homepage starts loading, kicks off
    /// a single find for `<query>` (forward search). Match counts
    /// are routed through the statusline; tracing also logs each
    /// `OnFindResult` tick so the smoke job can scrape them.
    #[arg(long, value_name = "QUERY")]
    pub find: Option<String>,
    /// Open this URL in an extra tab on launch. Repeatable; tabs are
    /// added in order after any restored session and the homepage.
    #[arg(long = "new-tab", value_name = "URL", action = clap::ArgAction::Append)]
    pub new_tab: Vec<String>,
    /// Skip session restore for this run. The homepage opens in a
    /// single tab and a fresh session file is written on exit.
    #[arg(long)]
    pub no_restore: bool,
    /// Print the saved session (one URL per line, `*` prefix for
    /// pinned tabs) to stdout and exit. Does not launch CEF.
    #[arg(long)]
    pub list_session: bool,
    /// Print every persisted permission decision and exit.
    /// Output: `<origin>\t<capability>\t<decision>\t<set_at>`.
    #[arg(long)]
    pub list_permissions: bool,
    /// Wipe the permissions table. Prints the count of rows removed.
    #[arg(long)]
    pub clear_permissions: bool,
    /// Drop every stored permission decision for `<ORIGIN>`. Prints
    /// the count of rows removed.
    #[arg(long, value_name = "ORIGIN")]
    pub forget_origin: Option<String>,
    /// Print every history entry (most-recent first) and exit.
    /// Debug aid until the history UI lands. See also `--history-limit`.
    #[arg(long)]
    pub list_history: bool,
    /// Frecency-search history for `<QUERY>` and print matches, best
    /// first. Mutually exclusive with `--list-history` (search wins).
    #[arg(long, value_name = "QUERY")]
    pub search_history: Option<String>,
    /// Maximum rows returned by `--list-history` / `--search-history`.
    /// Defaults to 100.
    #[arg(long, value_name = "N")]
    pub history_limit: Option<usize>,
    /// Print the telemetry on/off state, the on-disk counter file
    /// path, and the current counter table; exit 0. No CEF init.
    #[arg(long)]
    pub telemetry_status: bool,
    /// Reset every counter to zero (truncates the on-disk JSON to
    /// `{}`). No-op when telemetry is disabled. Prints "telemetry
    /// counters reset" and exits 0.
    #[arg(long)]
    pub reset_telemetry: bool,
    /// Print every captured panic report (most recent first) and
    /// exit 0. No CEF init.
    #[arg(long)]
    pub list_crashes: bool,
    /// Delete crash reports older than `crash_reporter.purge_after_days`.
    /// Prints "purged N reports" and exits 0.
    #[arg(long)]
    pub purge_crashes: bool,
    /// Phase 6 update channel: hit GitHub releases now, print the
    /// resolved status, exit 0. No CEF init. Honors
    /// `[updates] enabled = false` (prints `disabled` without any
    /// network call).
    #[arg(long)]
    pub check_for_updates: bool,
    /// Read the on-disk update cache and print the cached status. No
    /// network. No CEF init. The statusline reads the same cache.
    #[arg(long)]
    pub update_status: bool,
    /// Print every default-bound `PageAction` and the keys that bind
    /// it. Exits 0 — used to verify keyboard-only paths for the a11y
    /// audit. No CEF init.
    #[arg(long)]
    pub audit_keymap: bool,
    /// Override the default engine backend for this run. Synthesises a single
    /// instance with the chosen backend and routes every tab through it,
    /// ignoring `[engines]` config. Valid values: cef.
    #[arg(long, value_name = "NAME")]
    pub engine: Option<String>,
    /// URLs to open. Each becomes a new tab. When another buffr instance is
    /// already running on the same profile, these are forwarded to it and
    /// this process exits 0. Combined with `--new-tab` URLs for forwarding.
    #[arg(value_name = "URL")]
    pub urls: Vec<String>,
    /// Hidden smoke-test flag: launch the event loop, wait for the
    /// first `WindowEvent::RedrawRequested` (proves the windowing
    /// backend reached steady state and the compositor / window
    /// manager accepted the surface), then exit 0. Bounded by
    /// `--smoke-test-timeout-ms` (default 30 000) so CI never hangs.
    /// Used by the cross-platform CI smoke harness to catch
    /// regressions in the wayr / winit backends that don't surface
    /// at compile time.
    #[arg(long, hide = true)]
    pub smoke_test: bool,
    /// Smoke-test timeout in milliseconds. Process exits non-zero if
    /// no `RedrawRequested` event arrives within this budget. Only
    /// honoured when `--smoke-test` is set.
    #[arg(long, default_value = "30000", hide = true)]
    pub smoke_test_timeout_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_help_renders() {
        Cli::command().debug_assert();
    }

    #[test]
    fn version_flag_returns_pkg_version() {
        let cmd = Cli::command();
        let version = cmd.render_version();
        assert!(
            version.contains(env!("CARGO_PKG_VERSION")),
            "render_version output {version:?} missing CARGO_PKG_VERSION"
        );
    }

    #[test]
    fn long_help_contains_ascii_art() {
        let mut cmd = Cli::command();
        let help = cmd.render_long_help().to_string();
        assert!(
            help.contains(ART),
            "long_help missing embedded art.txt block; got:\n{help}"
        );
    }

    #[test]
    fn long_help_contains_pkg_version() {
        let mut cmd = Cli::command();
        let help = cmd.render_long_help().to_string();
        assert!(
            help.contains(env!("CARGO_PKG_VERSION")),
            "long_help missing CARGO_PKG_VERSION; got:\n{help}"
        );
    }
}
