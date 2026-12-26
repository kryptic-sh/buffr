# A config that fails to load is replaced by defaults

2026-12-23

`main` (`apps/buffr-app/src/main.rs`) logs a warning when
`buffr_config::load_and_validate` fails and runs with `Config::default()`. So
one bad value drops the keymap, `privacy.clear_on_exit` and everything else the
user set, and data the user asked to have cleared is kept, with only a log line
to say so. Found by reading, not reproduced. Question 4 of the
[refactor plan](../plan/refactor.md) turns on the answer.

The options:

- (a) Print the file and the key and exit non-zero. Both supervisors already
  take that as "likely CLI or config error" and do not restart. A launch from a
  desktop icon shows nothing.
- (b) Start on defaults with a visible notice. The browser still runs without
  the user's `clear_on_exit`.

Recommendation (not an answer): (a), because defaults drop
`privacy.clear_on_exit` and the supervisors already handle the exit.
