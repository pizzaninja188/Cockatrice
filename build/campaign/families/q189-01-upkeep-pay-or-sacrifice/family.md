# Family q189-01-upkeep-pay-or-sacrifice (3 cards)

Cards: Junún Efreet; Whipstitched Zombie; Wild Leotau.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v189/families/q189-01-upkeep-pay-or-sacrifice/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all three are empty: no pinned rulings for Junún Efreet, Whipstitched Zombie or Wild Leotau, read from the pinned rulings source rather than assumed); exact print lines in `build/campaign/queue-v189/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all three `PASS` in `build/campaign/queue-v189/revalidation.tsv` (exact pinned name, Oracle ID, cost, type line, printed P/T, mana value, colors, color identity, layout, Commander legality, normalized Oracle lines, XML presence, single-face, no registry/map/partial/blocked/exclusion/checklist collision). All are Commander-legal normal single-face creatures.
- Copy from / differences: all three copy the exact shipped Molting Harpy / Phantasmal Forces `AtBeginningOfUpkeep` Program with an optional `Choose` branch whose cost is the printed mana payment and whose otherwise branch is `Perform(Sacrifice(subject: Source))`.
  - Junún Efreet adds the printed Flying keyword, {1}{B}{B} 3/3 Efreet body, and the printed {B}{B} upkeep payment (`pay_bb`).
  - Whipstitched Zombie is the printed {1}{B} 2/2 Zombie with the printed {B} upkeep payment (`pay_b`).
  - Wild Leotau is the printed {2}{G}{G} 5/4 Cat with the printed {G} upkeep payment (`pay_g`).
- Reused evidence: shipped upkeep pay-or-sacrifice Program tests cover the shared optional-payment/sacrifice engine; the new actual-card scenarios distinguish every printed identity, paid cost and body/Flying, decline/sacrifice, opponent-upkeep non-trigger and rejected wrong-color payment.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared upkeep-choice/payment display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `junun_efreet.ron`, `whipstitched_zombie.ron`, `wild_leotau.ron`. Each has one `triggered_01` at-controller upkeep Program with the exact printed mana branch cost, `OracleLines` presentation per printed line, and a direct-RON review map covering the keyword line (Junún) and pay-or-sacrifice line.

## Rules and rulings

CR 503.1 (upkeep step), 603.1/603.2 (triggered ability), 118.12 (pay the printed mana or the unless result happens), 701.21a (sacrifice as the unless result) and 702.9 (Flying on Junún Efreet).

Pinned rulings disposition: none of the three cards has a pinned ruling. The empty snapshots were read from the pinned rulings input, not assumed.

Definitions are generic over player sets; the trigger is limited to the source controller's upkeep (`AtBeginningOfUpkeep { player: Controller }`).

## Evidence

- Intended red: `build/campaign/queue-v189/evidence/q189-red-canary-1.log` (exit 101) and `q189-red-canary-2.log` (exit 101) for this family's simplest Whipstitched Zombie and hardest Junún Efreet canaries; both failed with `MissingCard` while definitions were staged outside `data/`.
- Simplest canary green: `evidence/q189-green-simplest-1.log` (exit 0), 1/1 `q189_canary_upkeep_simplest_whipstitched_zombie`.
- Hardest canary green: `evidence/q189-green-hardest-1.log` (exit 0), 1/1 `q189_canary_upkeep_hardest_junun_efreet`.
- All six batch canaries green: `evidence/q189-green-canaries.log` (exit 0), 6/6.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 12/12 actual-card scenarios in `q189_batch_a`, including `q189_canary_upkeep_simplest_whipstitched_zombie`, `q189_canary_upkeep_hardest_junun_efreet` and `q189_upkeep_cards_pay_printed_cost_or_are_sacrificed` covering all three cards (`assert` exact cast cost/body/Flying, exact upkeep payment, decline/sacrifice, opponent-upkeep non-trigger, wrong-color payment atomic rejection) plus the shared underfunded-cast test.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 tests, including identity, exact upkeep Program shape/cost/branch/sacrifice, colors/color identities, bodies/keywords and refreshed fingerprints for all three cards.
- Preparation (`evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical card IDs, card conformance, all 17 exact focused tests, authoring lint `-D warnings`, all 11 direct-RON review maps with executable test references, and idempotent metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist flips and generated implemented-count update (7145 -> 7156 full; 8 partial unchanged); no unrelated fingerprint, fragment, exception or checklist drift. First preparation attempt stopped only at rustfmt ordering in the two new test modules and is retained as `evidence/evidence-preparation-format-failed.log` / `.exit`; formatting was applied and the rerun passed.
- `git diff --check` passed at freeze (`evidence/git-diff-check.log`).
- Independent review round 1 of `round1-review-bundle-q189-01-upkeep-pay-or-sacrifice` (bundle SHA-256 `78df1f3f872441e11238f4e8ee508cef5e25485b3fc8923ab1d6ea3b0a25cab4`): **APPROVED** for reviewed semantics, no blocking correctness defects and no missing required evidence. All 111 manifest-listed files matched their SHA-256 rows; source JSON, empty rulings, definitions, maps, tests, harnesses, fingerprints/checklist scope and evidence logs/exit codes were inspected. Accepted non-blocking nit (optional, no semantic effect): an explicit total-underfunded upkeep-payment attempt and a direct branch-presentation-line assertion in `q189_upkeep_shapes` were suggested as literal polish; the existing wrong-color/unpayable atomic rejection and map presentation coverage already exercise the path and the maps fix the lines, so this optional polish is deferred. No round 2 delta review was opened because there were no findings or changes.
- Final combined batch gate on unchanged committed tree `3ec82db5ef622f4edfda0bdecaa88ece92b8e997` via `build/campaign/run-final-gate.sh`: `verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2` PASS exit 0 covering all three queue-v189 families (`q189-01-upkeep-pay-or-sacrifice`, `q189-02-devoid-colorless-activated`, `q189-03-artifact-scry-activation`). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,475 passed / 0 failed / 1 ignored across 21 suites** (14,458 q188 baseline plus 17 new q189 tests: 12 scenario, 5 registry). Logs: `build/campaign/queue-v189/evidence/gate-batch-v189.log` / `.exit` and `build/verification-logs/verify-fc2b4de3-8e34-42c1-990b-d4f744b47ff2/summary.json`. Product commit `3ec82db5e` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `3ec82db5ef622f4edfda0bdecaa88ece92b8e997`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
- Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
