# Right-click in a popup window acts on the main window

2026-08-05

MEDIUM. Every browser's right-click lands in the shared context-menu sink with
its `browser_id` set, and nothing reads that id. The app drains the active
engine's requests, draws the menu over the main window and dispatches every item
against the active tab (`apps/buffr-app/src/context_menu.rs`), with the
coordinates read as main-window ones. So right-clicking an image in a popup
shows the menu on the main window, and "Copy Image" or "Back" act on the wrong
page. Found by reading.
