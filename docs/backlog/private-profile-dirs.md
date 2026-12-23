# Private profile directories can be left behind

2026-08-02

Each `buffr-app --private` run makes `$TMPDIR/buffr-private-<pid>-<rand>/`; 49
had piled up from three e2e suite runs. Someone who browses privately every day
would fill the temporary directory.

`fd9cd37` closed one path: the smoke test now drops the directory before
`_exit`. Still open:

- A normal quit drops it with `AppState`, but nobody has checked a plain
  `--private` run on disk. The leftovers came from e2e runs; that the scripts'
  `kill` of the app is the cause is a guess.
- The shutdown timeout, the smoke watchdog and, under `--smoke-test`, a failed
  renderer (`exit(4)`) exit without running `Drop`.
- Nothing removes what an earlier run left behind.
