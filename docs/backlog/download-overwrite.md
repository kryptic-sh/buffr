# A download replaces a file of the same name

2026-08-05

LOW-MEDIUM. `on_before_download` (`crates/buffr-cef/src/handlers.rs`) joins the
server's suggested name onto `default_dir` and passes it to `callback.cont`
without asking (`ask_each_time` defaults to false). `sanitise_filename` stops
traversal and never makes the name unique, so a page that offers `report.pdf`
would replace the one already there, where Chrome writes `report (1).pdf`.

Not verified: whether CEF itself overwrites at that call. Confirm that first; if
it does, add a `file (n)` pass or force `ask_each_time`.
