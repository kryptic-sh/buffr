# Refactor plan: decisions for the owner

2026-12-23

The [refactor plan](../plan/refactor.md) waits for the owner to start it, and
has four questions under "Decisions for the owner": where `main.rs`'s paint and
popup code goes, whether to delete `buffr-webkit`, whether to split `ci.yml`,
and whether the engine backend becomes an enum.

One thing to settle with the second question: GitHub has open `webkit:` and
`phase-3:` issues for the crate that deleting it would leave with nothing to
change.

Recommendation (not an answer): the plan's own under each question, (a), (a),
(a) and (b), each with its reason there.
