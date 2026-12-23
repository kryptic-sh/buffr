# Security notes

Deliberate behaviour that a security review would otherwise report again. Open
findings are in the [backlog](backlog/README.md).

## Any focus of a text field enters Insert mode

A focus on an editable field enters Insert mode, whether the user clicked or the
page called `.focus()` or autofocused. So a page can take keystrokes without a
gesture, including ones meant as browser keys. It is deliberate: a gesture
window dropped every focus the page drove itself (a dialog's search box,
anything after a fetch), and a field with a caret has to accept typing. The
comment in `drain_edit_focus_events` (`apps/buffr-app/src/main.rs`) has the
reasoning, and `tests/e2e/expectations.tsv` asserts it (`autofocus.html`). The
commits that chose it (`af1b37e`) and removed the unused gate field (`82f4a78`)
argue usability; neither weighs the keystroke capture.

## The console bridge is not a boundary against the page

The injected scripts talk to the browser through `console.log`, so a page can
read the nonce and forge for itself. What the nonce does and does not close is
in [hint mode](site/hint-mode.md#the-nonce). This is why the bridge must not be
trusted with anything a page should not be able to do; see
[the clipboard item](backlog/page-clipboard-write.md).

## Start URLs from config are not scheme-gated

`homepage`, `--homepage`, `new_tab_url` and the search engines' `url` templates
are not checked for `javascript:` or `data:`, unlike session and forwarded URLs.
They are the user's own config, which is trusted. For `homepage` there is a
second reason: an initial navigation has no document for `javascript:` to run in
(the comment on `is_startup_navigation_safe`, `70a357f`). That does not hold for
a search template, which `dispatch_omnibar` navigates the current tab to.
