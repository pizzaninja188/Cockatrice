# Family q189-03-artifact-scry-activation (3 cards)

Cards: Crystal Ball; Darksteel Pendant; Seer's Lantern.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v189/families/q189-03-artifact-scry-activation/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all three are empty: no pinned rulings for Crystal Ball, Darksteel Pendant or Seer's Lantern, read from the pinned rulings source rather than assumed); exact print lines in `build/campaign/queue-v189/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all three `PASS` in `build/campaign/queue-v189/revalidation.tsv` (exact pinned name, Oracle ID, cost, type line, printed P/T, mana value, colors, color identity, layout, Commander legality, normalized Oracle lines, XML presence, single-face, no registry/map/partial/blocked/exclusion/checklist collision). All are Commander-legal normal single-face colorless Artifacts.
- Copy from / differences: all three copy Lorehold Campus's activated `Scry(count: N)` shape with their printed mana/tap costs.
  - Crystal Ball is the printed {3} Artifact with `{1}, {T}: Scry 2` (no other ability).
  - Darksteel Pendant is the printed {2} Artifact with Darkmoss Bridge's Indestructible keyword and `{1}, {T}: Scry 1`.
  - Seer's Lantern is the printed {3} Artifact with Archaeological Dig's `{T}: Add {C}` colorless mana ability (`ProduceMana(options: [(c: 1)])`) and `{2}, {T}: Scry 1`.
- Reused evidence: shipped Lorehold Campus activated-Scry tests, Darkmoss Bridge Indestructible tests and Archaeological Dig colorless-mana-ability tests cover shared engines; the new actual-card scenarios distinguish every printed identity, exact cost, tap restriction, private scry choice and candidate count, over-selection/wrong-actor rejection, destination ordering, Indestructible survival against a real destroy effect, immediate mana ability and tapped-while-unusable path.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared casting/activation/Shatter/scry-choice display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `crystal_ball.ron`, `darksteel_pendant.ron`, `seers_lantern.ron`. Each maps its printed Oracle lines to the keyword, activated ability and (for Seer's Lantern) second activated mana ability paths, with exact costs and `Scry(count)`/`ProduceMana` payloads. Direct-RON review maps cover every printed line and primitive path.

## Rules and rulings

CR 602.1/602.2 (activation and printed costs), 118.3 (mana and tap payment), 701.22a-b (scry N), 702.12b (indestructible permanents are not destroyed by lethal damage or destroy effects) and 605.1a/605.3b (targetless mana ability resolves immediately).

Pinned rulings disposition: none of the three cards has a pinned ruling. The empty snapshots were read from the pinned rulings input, not assumed.

Definitions are generic over player sets; scry decisions belong to the activated artifact's controller as required by CR 701.22a-b.

## Evidence

- Intended red: `build/campaign/queue-v189/evidence/q189-red-canary-5.log` (exit 101) and `q189-red-canary-6.log` (exit 101) for this family's simplest Crystal Ball and hardest Seer's Lantern canaries; both failed with `MissingCard` while definitions were staged outside `data/`.
- Simplest canary green: `evidence/q189-green-simplest-3.log` (exit 0), 1/1 `q189_canary_scry_simplest_crystal_ball`.
- Hardest canary green: `evidence/q189-green-hardest-3.log` (exit 0), 1/1 `q189_canary_scry_hardest_seers_lantern`.
- All six batch canaries green: `evidence/q189-green-canaries.log` (exit 0), 6/6.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 12/12 actual-card scenarios in `q189_batch_a`, including `q189_canary_scry_simplest_crystal_ball`, `q189_canary_scry_hardest_seers_lantern`, `q189_scry_darksteel_pendant_indestructible_and_scry_one`, `q189_scry_artifacts_require_printed_activation_costs` and the shared underfunded-cast test. Scenarios assert exact cast and activation costs, colorless Artifact bodies, private scry choices over only the top N candidates with controller scope, over-selection and wrong-actor rejection, destination ordering (including Crystal Ball's keep-both two-card top-order prompt and unchanged final library), Darksteel Pendant surviving Shatter while a control artifact is destroyed, Seer's Lantern immediate {C} mana ability and tap lockout, and underfunded/tapped activation rejection.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 tests, including identities, Indestructible keyword, activated costs/effects (Scry 2, Scry 1, Add {C}, Scry 1) and refreshed fingerprints for all three cards.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical card IDs, card conformance, all 17 exact focused tests, authoring lint `-D warnings`, all 11 direct-RON review maps with executable test references, and idempotent metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist flips and generated implemented-count update (7145 -> 7156 full; 8 partial unchanged); no unrelated fingerprint, fragment, exception or checklist drift. First preparation attempt stopped only at rustfmt ordering in the two new test modules and is retained as `evidence/evidence-preparation-format-failed.log` / `.exit`; formatting was applied and the rerun passed.
- `git diff --check` passed at freeze (`evidence/git-diff-check.log`).
- Independent review round 1 of `round1-review-bundle-q189-03-artifact-scry-activation` (bundle SHA-256 `53275feb47013929537cf468080e509460208b3f447e383bdb21ef112e7fd127`): **APPROVED** for reviewed semantics, no blocking correctness defects, no missing required evidence and no optional improvements. All 111 manifest-listed files matched their SHA-256 rows; source JSON, empty rulings, definitions, maps, scenario/registry tests, harnesses, checklist/fingerprint diff scope and evidence logs/exit codes were inspected. No round 2 delta review was opened because there were no findings or changes.
- Final combined batch gate on unchanged committed tree `3ec82db5ef622f4edfda0bdecaa88ece92b8e997` via `build/campaign/run-final-gate.sh`: `verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2` PASS exit 0 covering all three queue-v189 families (`q189-01-upkeep-pay-or-sacrifice`, `q189-02-devoid-colorless-activated`, `q189-03-artifact-scry-activation`). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,475 passed / 0 failed / 1 ignored across 21 suites** (14,458 q188 baseline plus 17 new q189 tests: 12 scenario, 5 registry). Logs: `build/campaign/queue-v189/evidence/gate-batch-v189.log` / `.exit` and `build/verification-logs/verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2/summary.json`. Product commit `3ec82db5e` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `3ec82db5ef622f4edfda0bdecaa88ece92b8e997`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
- Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
