# Packaging and CI loose ends

2026-12-22

Found by reading; no package was built.

- **`brew-tap` and `scoop-bucket` publish prerelease tags.** Give both jobs the
  `if: ${{ !contains(github.ref_name, '-') }}` that `aur-bin` has; the shared
  `brew-tap` and `scoop-bucket` actions refuse such tags because the newest
  version there would become the prerelease.
- **A red e2e run does not stop a release:** `publish-github-release` in
  `ci.yml` does not need `edit-mode-e2e`.
- **The source PKGBUILD installs fewer runtime files than the other packages.**
  `package()` in `xtask/templates/PKGBUILD.in` installs `libcef.so`, `locales/`,
  the `*.pak` files and `icudtl.dat`; `stage_payload` in `xtask/src/main.rs`
  also ships `v8_context_snapshot.bin`, `libEGL.so`, `libGLESv2.so`,
  `libvk_swiftshader.so`, `libvulkan.so.1` and `vk_swiftshader_icd.json`.
  Neither names `chrome-sandbox`, and whether an installed package needs it was
  not checked.
- **The AUR `depends` list is written twice**, in `pkg/aur/PKGBUILD-bin.in`
  (published as `buffr-bin`) and `xtask/templates/PKGBUILD.in`, and nothing
  keeps them in step.
- **Two `xtask` tests can get the same directory.** The `tempdir()` helper names
  it by process id and clock nanoseconds, so two tests of one `cargo test`
  process that start in one tick share it, and the first to finish deletes the
  other's files (nextest, which CI runs, is not exposed). Add a per-process
  counter.
