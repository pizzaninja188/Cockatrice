# Family q192-01-damage-activated-permanents (4 cards)

Cards: Aladdin's Ring; Rod of Ruin; Stinging Barrier; Lightning-Core Excavator.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v192/families/q192-01-damage-activated-permanents/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all four empty, 0 pinned rulings each); exact print lines in `build/campaign/queue-v192/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all four `PASS` in `build/campaign/queue-v192/revalidation.tsv` against the selection-time clean state and pinned bulk/rulings. All are Commander-legal normal single-face cards present in the pinned bulk and `cards-validation.xml`, absent from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, maps and the registry, and unchecked in live `CARDS.md`.
- Copy from / differences:
  - Aladdin's Ring copies Anaba Shaman's `{mana}, {T}` any-target `DamageTarget` activation at the printed `{8}` cost and 4 damage, with the colorless `{8}` Artifact body.
  - Rod of Ruin copies the same Anaba Shaman shape at the printed `{3}` activation, 1 damage and `{4}` Artifact body.
  - Stinging Barrier copies Alabaster Wall's printed `Defender` keyword and 0/4 Wall body plus Anaba Shaman's `{U}, {T}` 1-damage any-target activation.
  - Lightning-Core Excavator copies Springjaw Trap/Aeolipile's `{5}, {T}, SacrificeSelf` any-target `DamageTarget(amount: 3)` with the printed `{1}` 0/3 artifact Golem body.
- Reused evidence: shipped `artifact_sac_ping_batch` and `q39_tap_ping_batch` cover `DamageTarget(AnyTarget)` activation, tap/sacrifice costs, summoning sickness and stale-target fizzle on their own cards; new actual-card scenarios distinguish each printed cost/body/amount, player/creature damage, stale-target fizzle, illegal/underfunded/foreign-control rejections and preservation.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared mana/activation/target/damage display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `aladdins_ring.ron`, `rod_of_ruin.ron`, `stinging_barrier.ron`, `lightning-core_excavator.ron`. Direct-RON review maps cover every printed line and primitive path.

## Rules and rulings

CR 602.1/602.2 (activated abilities), 118.3 (paying costs), 701.26 (tap cost), 701.21a (sacrifice as a cost), 115.1a/115.4 (any target chosen at activation), 120.3 (damage), 608.2b (stale targets), 702.3b-c (Defender), 704.5g (lethal damage) and 113.6/611.2a (ability resolution). No pinned card rulings exist for any of the four cards.

## Evidence

- Intended red: `build/campaign/queue-v192/evidence/20261218-105841-342-q192-red-canary.log` (exit 101), simplest Rod of Ruin and hardest Lightning-Core Excavator canaries failed with `MissingCard` while definitions were staged outside `data/`.
- Green canaries: `evidence/20261218-111335-127-q192-green-canary.log` (exit 0), both exact fully-qualified canaries passed on final content.
- Focused scenario green: `evidence/20261218-120501-243-q192-scenario-tests-round2.log` (exit 0), 19/19 batch actual-card scenarios including this family's cast/activation/stale-target-fizzle/rejection/canary tests; focused registry green: `evidence/20261218-112936-726-q192-registry-tests.log` (exit 0), 5/5 including identity, damage shapes and fingerprints.
- Preparation (`build/campaign/queue-v192/evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical card IDs, card conformance, all 24 exact focused tests, authoring lint `-D warnings`, 12 direct-RON maps with executable test references, and idempotent metadata Refresh (12 fingerprint rows and 12 checklist flips; 7180 -> 7192 full, 8 partial unchanged; no unrelated drift). Pre-freeze formatting/Clippy failures were corrected; the post-round-1 rerun passed. `git diff --check` passed at freeze.
- Independent review round 1 (bundle SHA-256 `1b05a508ba52bd83f4928129cab5e1a313feb1fec4fbe6797b7bb742aaef0988`): **CHANGES REQUIRED** for missing actual-card stale-target fizzle evidence; fixed by `q192_damage_cards_fizzle_on_stale_targets_preserving_costs_and_bystanders` and updated maps/focused manifest. Non-blocking nits (record overstatement, Lightning-Core Excavator map wording) corrected. Delta review round 2 (bundle SHA-256 `986f455894f0513a366e095a88122cdf2a325da22d4e6987f674c61e1ce1acb4`): **APPROVED for reviewed semantics**, no blocking defects and no missing evidence; accepted non-blocking Lightning-Core Excavator map-wording nit fixed (prose only). Combined final gate pending.
- Final combined batch gate on unchanged committed tree `e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1` via `build/campaign/run-final-gate.sh`: `verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b` PASS exit 0 covering all three queue-v192 families (`q192-01-damage-activated-permanents`, `q192-02-snow-activated-creatures`, `q192-03-etb-exile-until-leaves`, 12 cards). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,540 passed / 0 failed / 1 ignored across 21 suites** (the 14,516 q191 baseline plus 24 new q192 tests: 19 scenario, 5 registry). Logs: `build/campaign/queue-v192/evidence/gate-batch-v192.log` / `.exit` and `build/verification-logs/verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b/summary.json`. Product commit `e40f81a1d` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond existing shared display surfaces).
