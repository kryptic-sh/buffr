# Release checks not yet made

2026-08-02

- **Completions and man page, not seen installed.** Check `man buffr` and
  `buffr <Tab>` from the AUR package, the cask (`brew style` has not read the
  new stanzas) and the classic snap, where `completer:` has never been tried.
  v0.15.0 is published with them, and no check is recorded.
- **hodl has not released since its publish jobs got pinned SSH host keys.** The
  sibling repositories had carried an unexpanded `~` under `accept-new`, so none
  verified the host. The others have since released; hodl's newest release is
  v0.7.1, and its jobs now call the shared `aur-bin` and `brew-tap` actions.
  Watch its next one.
