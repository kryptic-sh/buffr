# Development notes

## A CEF upgrade that never loads a page

It may be hanging in `cef_initialize`, not on the GPU. The 151 bump was reverted
after GPU and Wayland switch experiments that changed nothing. On 152 the same
symptom was Chromium's Linux first-run EULA dialog blocking there, fixed with
`--no-first-run` (whether 151 had the same cause was not checked). Look for
buffr's `cef initialized` log line first, and get a backtrace by launching
`buffr-app` under `gdb` (`ptrace_scope=1` blocks attaching). The log line
"'--ozone-platform=wayland' is not compatible with Vulkan" is benign: working
148 builds print it too.

## Behaviour that looks wrong and is not

- Under llvmpipe, startup logs a `vkAcquireNextImageKHR` fence-in-use validation
  error. It renders correctly.

## Packaging: completions and man page left out

The Flatpak, MSI and DMG install no completions or man page, on purpose. A
Flatpak exports neither to the host, and its `buffr` launches `buffr-app`, which
has no `--completions`; Windows has no man pages and the MSI adds nothing to
`PATH`; a DMG is dragged into place. The snap registers bash completion only,
which is what snapd offers.

## Parked branches

Three branches with unmerged work are kept as tags:
`archive/gpu-compositor-poc`, `archive/wl-subsurface-poc` (the subsurface
compositing work) and `archive/wxs-codepage-fix`. `archive/*` does not match the
`v*` release trigger. All predate the rename of `apps/buffr` to `apps/buffr-app`
(`bec1f30`), so they need a real rebase, not a cherry-pick.

## Working in the tree

- **Never remove a canary edit with a git restore.** `git checkout-index -f` and
  `git checkout HEAD --` drop unstaged work, and once destroyed a finished
  `buffr-engine` permissions change. Stage the work first, add the canary, then
  remove it by replacing the text; an empty `git diff --stat` shows it is gone.
- **rust-analyzer goes stale after large moves**, reporting used functions as
  unused and inventing missing fields. Trust
  `cargo clippy --all-targets -- -D warnings`.
- **Widening visibility with a regex hits function parameters too**, in
  multi-line signatures. Edit named blocks after reading them.
