//! Page-mode action enum + mode states.
//!
//! [`PageAction`] is what the keymap dispatcher emits. The host (CEF
//! shell) translates each into a CEF command. Variants here include
//! both nullary actions (`Reload`, `TabClose`) and count-bearing
//! scrolls (`ScrollDown(u32)`).
//!
//! Mode-transition actions (`OpenOmnibar`, `EnterHintMode`,
//! `EnterInsertMode`, `EnterMode`) are emitted to the host *and* drive
//! [`crate::engine::Engine::set_mode`] at the same point — see the
//! design note at the top of `engine.rs`.

use serde::{
    Deserialize,
    Serialize,
};

/// Page-mode FSM states. Distinct from the status-line mode summary —
/// `PageMode` is what the keymap trie dispatches against.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageMode {
    #[default]
    Normal,
    Visual,
    Command,
    Hint,
    /// Insert-mode is active; keystrokes route through
    /// [`crate::engine::Engine::feed_edit_mode_key`] which (post-Phase
    /// 2) hands off to `hjkl_editor::Editor`.
    Insert,
}

impl PageMode {
    /// Lowercase canonical name, e.g. `"normal"`. The single source of
    /// the mode→label table: the statusline (buffr-ui), the window title
    /// (buffr-app) and the keymap/config error messages used to each
    /// carry their own copy (C-T1), which drifted into UPPERCASE /
    /// lowercase variants. Call sites that want the uppercase label do
    /// `.name().to_uppercase()`.
    pub fn name(self) -> &'static str {
        match self {
            PageMode::Normal => "normal",
            PageMode::Visual => "visual",
            PageMode::Command => "command",
            PageMode::Hint => "hint",
            PageMode::Insert => "insert",
        }
    }
}

/// Page-level actions emitted by the modal dispatcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageAction {
    // -- scroll --------------------------------------------------------
    ScrollUp(u32),
    ScrollDown(u32),
    ScrollLeft(u32),
    ScrollRight(u32),
    ScrollPageUp,
    ScrollPageDown,
    /// `<C-f>` — full-window forward scroll.
    ScrollFullPageDown,
    /// `<C-b>` — full-window back scroll.
    ScrollFullPageUp,
    ScrollHalfPageDown,
    ScrollHalfPageUp,
    ScrollTop,
    ScrollBottom,

    // -- tabs ---------------------------------------------------------
    TabNext,
    TabPrev,
    TabClose,
    TabNew,
    /// Open a fresh tab adjacent to the active tab. The apps layer also
    /// auto-opens the omnibar after creation so the user can type a URL.
    /// Inserts the new tab immediately to the right of the active tab.
    TabNewRight,
    /// Open a fresh tab adjacent to the active tab. The apps layer also
    /// auto-opens the omnibar after creation so the user can type a URL.
    /// Inserts the new tab immediately to the left of the active tab.
    TabNewLeft,
    /// Pin / unpin the active tab. Toggle — pinned tabs sort first;
    /// pin does **not** prevent close. Default keybind `<leader>p`.
    PinTab,
    /// Re-open the most recently closed tab. Repeated invocation
    /// pops further entries from the close stack so successive
    /// closes can be undone in reverse order. Default keybind `u`.
    ReopenClosedTab,
    /// Paste a URL from the clipboard into a new tab adjacent to the
    /// active one. The clipboard text must classify as Url or Host
    /// (per buffr-config's `classify_input`); other content is a
    /// no-op. `after = true` inserts to the right (`p`), `false` to
    /// the left (`P`).
    PasteUrl {
        after: bool,
    },
    /// Reorder the tab list. Currently unbound; reserved for the
    /// eventual mouse-drag handler.
    TabReorder {
        from: u32,
        to: u32,
    },
    /// Shuffle the active tab one slot left in the strip. Default
    /// keybind `<C-S-h>`; clamps at index 0.
    MoveTabLeft,
    /// Shuffle the active tab one slot right in the strip. Default
    /// keybind `<C-S-l>`; clamps at the last index.
    MoveTabRight,

    // -- history ------------------------------------------------------
    HistoryBack,
    HistoryForward,
    Reload,
    /// Hard reload bypassing cache (`<C-r>`).
    ReloadHard,
    StopLoading,

    // -- mode transitions --------------------------------------------
    OpenOmnibar,
    OpenCommandLine,
    EnterHintMode,
    /// Background-tab variant of hint mode (`F` in vimium).
    EnterHintModeBackground,
    /// Generic mode-transition variant. Equivalent to the more
    /// specific `OpenOmnibar`/`OpenCommandLine`/`EnterHintMode`/
    /// `EnterInsertMode` actions but parameterised — useful for user
    /// config that wants `<F2>` → command mode.
    EnterMode(PageMode),

    // -- find ---------------------------------------------------------
    /// `/` (forward) or `?` (backward).
    Find {
        forward: bool,
    },
    FindNext,
    FindPrev,

    // -- yank ---------------------------------------------------------
    /// Yank the current page URL. Phase 2 emits the action; clipboard
    /// plumbing lands with the host wiring in `buffr-core`.
    YankUrl,
    /// Yank the active text selection in the page to the system
    /// clipboard. Bound to `y` in Visual mode. After the copy, the
    /// apps layer transitions back to Normal.
    YankSelection,

    // -- zoom ---------------------------------------------------------
    ZoomIn,
    ZoomOut,
    ZoomReset,

    // -- devtools / misc ---------------------------------------------
    OpenDevTools,

    // -- downloads ----------------------------------------------------
    /// Delete every `Completed` download row. Does not have a default
    /// keybinding — there's no obvious vim-flavored chord — so it's
    /// reachable only via user config (`[keymap.normal] "..." =
    /// "clear_completed_downloads"`) or the eventual `:downloads`
    /// command line in Phase 3 chrome work.
    ClearCompletedDownloads,

    /// Defer to the embedded `hjkl_engine::Editor`. Keystroke
    /// unchanged; the modal dispatcher swallows nothing on this path.
    EnterInsertMode,

    /// Focus the first text input on the page and enter insert mode.
    /// Vieb's `gi` / `insertAtFirstInput`.
    FocusFirstInput,

    /// Exit insert mode unconditionally — blurs the focused DOM element
    /// and returns the engine to PageMode::Normal.
    ExitInsertMode,

    // -- engine -----------------------------------------------------------
    /// Rebind the active tab to a different rendering engine. The apps
    /// layer snapshots the current URL, closes the tab on the source
    /// engine, and reopens it on the target engine identified by `id`.
    /// Emits a status-line error when `id` is not registered.
    Engine(String),
}

impl PageAction {
    /// Whether the action is safe to fire from an OS auto-repeat
    /// keystroke. Idempotent or stream-friendly actions (scrolls, tab
    /// cycling, history nav, find-next, zoom) return `true`; one-shot
    /// state mutations (close tab, paste, mode change, devtools) return
    /// `false` so holding the key doesn't spam them.
    pub fn is_repeatable(&self) -> bool {
        use PageAction::*;
        matches!(
            self,
            ScrollUp(_)
                | ScrollDown(_)
                | ScrollLeft(_)
                | ScrollRight(_)
                | ScrollPageUp
                | ScrollPageDown
                | ScrollFullPageDown
                | ScrollFullPageUp
                | ScrollHalfPageDown
                | ScrollHalfPageUp
                | TabNext
                | TabPrev
                | MoveTabLeft
                | MoveTabRight
                | HistoryBack
                | HistoryForward
                | FindNext
                | FindPrev
                | ZoomIn
                | ZoomOut
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_mode_serde_round_trip() {
        let s = toml::to_string(&Wrap {
            m: PageMode::Visual,
        })
        .unwrap();
        let back: Wrap = toml::from_str(&s).unwrap();
        assert_eq!(back.m, PageMode::Visual);
    }

    #[test]
    fn page_mode_name_maps_every_variant() {
        // The single mode→label source (C-T1): uppercase call sites
        // derive from this, so the strings here ARE the statusline and
        // window-title labels.
        assert_eq!(PageMode::Normal.name(), "normal");
        assert_eq!(PageMode::Visual.name(), "visual");
        assert_eq!(PageMode::Command.name(), "command");
        assert_eq!(PageMode::Hint.name(), "hint");
        assert_eq!(PageMode::Insert.name(), "insert");
        // The uppercase form used by statusline/window title.
        assert_eq!(PageMode::Insert.name().to_uppercase(), "INSERT");
    }

    #[test]
    fn page_action_serde_round_trip_unit() {
        let s = toml::to_string(&Wrap2 {
            a: PageAction::Reload,
        })
        .unwrap();
        let back: Wrap2 = toml::from_str(&s).unwrap();
        assert_eq!(back.a, PageAction::Reload);
    }

    #[test]
    fn page_action_serde_round_trip_count() {
        let s = toml::to_string(&Wrap2 {
            a: PageAction::ScrollDown(5),
        })
        .unwrap();
        let back: Wrap2 = toml::from_str(&s).unwrap();
        assert_eq!(back.a, PageAction::ScrollDown(5));
    }

    #[derive(Serialize, Deserialize)]
    struct Wrap {
        m: PageMode,
    }

    #[derive(Serialize, Deserialize)]
    struct Wrap2 {
        a: PageAction,
    }
}
