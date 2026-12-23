# The fuzz, webkit and poc lockfiles are stale

2026-12-22

`cargo metadata --locked` refuses the lockfiles of `fuzz`, `crates/buffr-webkit`
and `apps/buffr-poc`; none holds `buffr-cli` or an app crate, and all three
still lock chrono (RUSTSEC-2026-0543). Nothing turns red: `fuzz.yml` runs
without `--locked` and CI builds neither of the others.

Refresh each with a networked `cargo metadata --manifest-path <its Cargo.toml>`
and commit the result. `buffr-poc` also needs a `wayr` checkout beside this
repository (a path dependency). This moves more than the workspace's versions
(an offline try on `fuzz` added `aws-lc-rs`), so check it with a fuzz run, and
the other two with builds where WPE WebKit is installed.
