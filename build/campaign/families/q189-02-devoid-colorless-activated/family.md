# Family q189-02-devoid-colorless-activated (5 cards)

Cards: Blinding Drone; Havoc Sower; Maw of Kozilek; Prophet of Distortion; Slaughter Drone.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v189/families/q189-02-devoid-colorless-activated/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all five are empty: no pinned rulings for these cards, read from the pinned rulings source rather than assumed); exact print lines in `build/campaign/queue-v189/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all five `PASS` in `build/campaign/queue-v189/revalidation.tsv` (exact pinned name, Oracle ID, cost, type line, printed P/T, mana value, colors, color identity, layout, Commander legality, normalized Oracle lines, XML presence, single-face, no registry/map/partial/blocked/exclusion/checklist collision). All are Commander-legal normal single-face Eldrazi Drone creatures with printed colored pips in their mana costs, colorless faces via Devoid and printed color identities.
- Copy from / differences: each copies the shipped Stalking Drone face-level `CharacteristicDefiningAbility::Devoid` CDA (colorless in every zone, printed colored pip still contributes color identity under CR 903.4) plus one activated ability whose printed mana cost includes `{C}`.
  - Blinding Drone copies Akroan Jailer's single-target tap shape with printed `{C}, {T}` costs and `{1}{U}` 1/3 body.
  - Havoc Sower copies the reviewed one-shot self-pump `PumpTarget(power: 2, toughness: 1, subject: Source)` shape with printed `{1}{C}` cost and `{3}{B}` 3/3 body.
  - Maw of Kozilek copies Flowstone Wyvern's `PumpTarget(power: 2, toughness: -2, subject: Source)` with printed `{C}` cost and `{3}{R}` 2/5 body.
  - Prophet of Distortion copies Azure Mage's mana-only activated draw shape with printed `{3}{C}` cost and `{U}` 1/2 body.
  - Slaughter Drone copies Pestilent Wolf / Battlefly Swarm's self `GrantKeywords(subject: Source, keywords: [Deathtouch])` with printed `{C}` cost and `{1}{B}` 2/2 body.
- Reused evidence: shipped Stalking Drone Devoid/colorless activation tests, Akroan Jailer tap target tests, pump/cleanup tests, Azure Mage activated draw tests and Pestilent Wolf deathtouch-grant/cleanup tests cover shared engines; the new actual-card scenarios distinguish every printed identity, colorless body/type, `{C}` cost, effect, cleanup expiry, illegal/missing targets, colored-only and zero-mana rejection, stale target and tap-while-tapped paths.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared casting/targeting/activation-payment display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `blinding_drone.ron`, `havoc_sower.ron`, `maw_of_kozilek.ron`, `prophet_of_distortion.ron`, `slaughter_drone.ron`. Each has one face-level `characteristic_defining_abilities` Devoid entry mapped to Oracle line 1 and one identified `activated_abilities` entry mapped to Oracle line 2, with explicit target group on Blinding Drone and typed costs/effects. Direct-RON review maps cover both printed lines and primitive paths.

## Rules and rulings

CR 702.114a (Devoid is a characteristic-defining ability: colorless in every zone), 903.4 (colored mana symbols still count for color identity), 107.4j ({C} is one colorless mana), 602.1/602.2 (activation and printed cost), 118.3 (mana/tap payment), 115.1 (one creature target), 701.26 (tap), 608.2b (stale-target resolution revalidation), 611.2a/613.4c (until-end-of-turn P/T modification), 514.2 (cleanup expiry), 121.1 (draw), 702.2 (deathtouch) and 611.2a/514.2 (until-end-of-turn keyword grant).

Pinned rulings disposition: none of the five cards has a pinned ruling. The empty snapshots were read from the pinned rulings input, not assumed.

Definitions are generic over player sets and target controllers; no format-specific assumptions.

## Evidence

- Intended red: `build/campaign/queue-v189/evidence/q189-red-canary-3.log` (exit 101) and `q189-red-canary-4.log` (exit 101) for this family's simplest Prophet of Distortion and hardest Blinding Drone canaries; both failed with `MissingCard` while definitions were staged outside `data/`.
- Simplest canary green: `evidence/q189-green-simplest-2.log` (exit 0), 1/1 `q189_canary_devoid_simplest_prophet_of_distortion`.
- Hardest canary green: `evidence/q189-green-hardest-2.log` (exit 0), 1/1 `q189_canary_devoid_hardest_blinding_drone`.
- All six batch canaries green: `evidence/q189-green-canaries.log` (exit 0), 6/6.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 12/12 actual-card scenarios in `q189_batch_a`, including `q189_canary_devoid_simplest_prophet_of_distortion`, `q189_canary_devoid_hardest_blinding_drone`, `q189_devoid_sower_and_maw_pump_until_cleanup`, `q189_devoid_slaughter_drone_grants_deathtouch` and the shared underfunded-cast test. Scenarios assert exact cast/activation costs and bodies, colorless faces on the battlefield (plus hand/graveyard for the Devoid CDA), tap-target resolution and stale-target fizzle, two self-pump activations and +2/+1 or +2/-2 values with cleanup expiry, draw one, deathtouch grant only to the source with cleanup expiry, and atomic rejection of colored-only, zero-mana, underfunded and illegal-target paths.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 tests, including identities, colorless faces, color identities from the printed colored pips, exact Devoid CDAs, activated costs/effects/targeting and refreshed fingerprints for all five cards.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical card IDs, card conformance, all 17 exact focused tests, authoring lint `-D warnings`, all 11 direct-RON review maps with executable test references, and idempotent metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist flips and generated implemented-count update (7145 -> 7156 full; 8 partial unchanged); no unrelated fingerprint, fragment, exception or checklist drift. First preparation attempt stopped only at rustfmt ordering in the two new test modules and is retained as `evidence/evidence-preparation-format-failed.log` / `.exit`; formatting was applied and the rerun passed.
- `git diff --check` passed at freeze (`evidence/git-diff-check.log`).
- Independent review round 1 of `round1-review-bundle-q189-02-devoid-colorless-activated` (bundle SHA-256 `646ef4a8385ec71eea8659a36342e02cd821b5645e57847b1d1464018186341c`): **APPROVED** for reviewed semantics, no blocking correctness defects, no missing required evidence and no optional improvements. All 111 manifest-listed files matched their SHA-256 rows; source JSON, empty rulings, definitions, maps, scenario/registry tests, harnesses, independently recomputed fingerprints, checklist/fingerprint diff scope and evidence logs/exit codes were inspected. No round 2 delta review was opened because there were no findings or changes.
- Final combined batch gate on unchanged committed tree `3ec82db5ef622f4edfda0bdecaa88ece92b8e997` via `build/campaign/run-final-gate.sh`: `verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2` PASS exit 0 covering all three queue-v189 families (`q189-01-upkeep-pay-or-sacrifice`, `q189-02-devoid-colorless-activated`, `q189-03-artifact-scry-activation`). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,475 passed / 0 failed / 1 ignored across 21 suites** (14,458 q188 baseline plus 17 new q189 tests: 12 scenario, 5 registry). Logs: `build/campaign/queue-v189/evidence/gate-batch-v189.log` / `.exit` and `build/verification-logs/verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2/summary.json`. Product commit `3ec82db5e` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `3ec82db5ef622f4edfda0bdecaa88ece92b8e997`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
- Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
