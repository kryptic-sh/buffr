# Backlog

Open work only, one line per item: its title, linked to its file in this
directory, and its issue number if it has one. The commit that closes an item
deletes its file and its line.

## Waiting on the owner

- [Refactor plan: decisions for the owner](refactor-plan-decisions.md)
- [A browser engine in Rust, from scratch](rust-browser-engine.md)
- [Edit mode does not work inside iframes](edit-mode-in-iframes.md)
- [Edit mode does not see closed shadow roots](closed-shadow-roots.md)
- [A config that fails to load is replaced by defaults](config-load-failure.md)
- [Settle where the publish secrets live](publish-secrets-home.md)
- [Small questions waiting on an answer](small-owner-questions.md)

## Next

- [CEF tabs never get a title or load progress](tab-titles-and-progress.md)
- [The Windows UI thread hangs after the first frame](windows-ui-hang.md)
- [A page can overwrite the system clipboard](page-clipboard-write.md)

## Browser

- [A download replaces a file of the same name](download-overwrite.md)
- [The idle inhibitor can release or keep the screen lock wrongly](idle-inhibitor.md)
- [Multi-engine configs lose or misroute things](multi-engine-bugs.md)
- [Right-click in a popup window acts on the main window](popup-context-menu.md)
- [Private profile directories can be left behind](private-profile-dirs.md)
- [Small chrome and edit-mode bugs](small-ui-bugs.md)

## Security

- [Hardening left from the audits](security-hardening.md)

## Windows and macOS

- [No tests run on Windows or macOS](windows-macos-tests.md)
- [Windows supervisor and named pipes](windows-supervisor-and-pipes.md)

## Performance

- [Chrome text is looked up and walked twice](chrome-text-cost.md)
- [Work done on every tick, keystroke or request](per-tick-work.md)

## buffr-webkit

- [buffr-webkit is unbuilt and has known bugs](webkit-crate.md)

## Dependencies

- [Move windowing and rendering to crcbl](move-to-crcbl.md)

## Build, CI and packaging

- [cef-dll-sys downloads a second libcef](cef-downloaded-twice.md)
- [Packaging and CI loose ends](packaging-and-ci-loose-ends.md)
- [Scope PR CI runs to the jobs a change needs](scope-pr-ci-runs.md)
- [The fuzz, webkit and poc lockfiles are stale](stale-lockfiles.md)

## Checks and cleanups

- [Small code cleanups](code-cleanups.md)
- [Behaviour nobody has seen running](manual-checks.md)
- [Release checks not yet made](release-checks.md)
- [What the reviews did not cover](review-coverage-gaps.md)
- [Stale docs and comments](stale-docs-and-comments.md)
