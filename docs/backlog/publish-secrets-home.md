# Settle where the publish secrets live

2026-12-23

`aur-bin`, `brew-tap` and `scoop-bucket` in `ci.yml` read `AUR_SSH_KEY`,
`BREW_SSH_KEY` and `SCOOP_SSH_KEY` from the organisation: the repository has no
`release` environment and no secrets of its own (`gh api`, 2026-12-23). The
owner is asked once for all repositories, because two recorded decisions
contradict each other. It is neither decided nor done.

- **Move them into a `release` environment** (decided 2026-12-13): only a job
  that names the environment reads them. It needs the environment, with a `v*`
  tag policy, and the owner setting each value with
  `gh secret set <NAME> --env release -R kryptic-sh/buffr`.
- **Keep them on the organisation** (decided 2026-12-18): keys are rotated in
  one place for all repositories.

No recommendation: the question is which of the two recorded decisions stands.
