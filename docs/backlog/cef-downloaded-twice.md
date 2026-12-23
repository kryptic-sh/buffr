# cef-dll-sys downloads a second libcef

2026-12-23

The build script of `cef-dll-sys` accepts `CEF_PATH` only when the directory
holds an `archive.json` naming the version the crate expects; otherwise it
prints "CEF_PATH is invalid" and downloads that version. `cargo xtask fetch-cef`
writes no such file, and takes the newest stable build of the major version,
which need not be the crate's (156.0.35 against 156.0.31 when found). So a clean
build fetches CEF twice, and can link one build while shipping another of the
same API version.

Seen on a developer machine on CEF 152: beside `fetch-cef`'s tree,
`vendor/cef/linux64/152.0.6/cef_linux_x86_64/` held a second `libcef.so` and an
`archive.json`, the build script's layout, from the same archive downloaded
again two hours later (2026-09-15). The fix is to have `fetch-cef` take the
crate's exact version and write `archive.json`.
