# Windows supervisor and named pipes

2026-08-05

All found by reading; no Windows run.

- **Stale variables reach the browser.** `build_environment_block`
  (`apps/buffr/src/main.rs`) starts from `vars_os` and only adds, so an
  inherited `BUFFR_SUPERVISOR_PIPE` or `BUFFR_SUPERVISOR_CLEAN_FLAG` survives
  when the supervisor sets none. The Unix path removes them.
- **MEDIUM: each connect timeout leaks a thread and a pipe instance.**
  `heartbeat_pipe_loop` blocks in `ConnectNamedPipe` with no overlapped I/O and
  nothing can cancel or join it, unlike the Unix side (`hb_cancel`,
  `accept_deadline`). The leak is certain from the code. Inference: the next
  child may be matched to the stale instance, time out too, and count as a crash
  until the limit.
- **MEDIUM: another local user can force a restart loop.** The heartbeat pipe is
  `\\.\pipe\buffr-supervisor-<pid>`, created with a null security descriptor
  (Microsoft documents the default as readable by everyone), and the first
  connection counts as the child. A stranger's connection starts the watchdog,
  no pings arrive, and three kills in 30 s end the supervisor. Use a random
  name, a creator-only DACL or handle inheritance.
- **LOW: the single-instance pipe does not check its peer.** `peer_is_us`
  (`apps/buffr-app/src/single_instance.rs`) returns true on Windows, and the
  forward allow-list includes `file`, `about` and `chrome`, so another user who
  can open the pipe can make a URL open in this user's browser. Check the peer's
  credentials or restrict the pipe; the default DACL was not checked.
