# Family q184-02-dies-simple-effects (7 cards)

Cards: Tattered Mummy; Blistergrub; Sell-Sword Brute; Smoldering Efreet; Youthful Scholar; Bogardan Firefiend; Infectious Host.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v184/families/q184-02-dies-simple-effects/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory; exact print lines in `build/campaign/queue-v184/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all seven `PASS` in `build/campaign/queue-v184/revalidation.tsv` against the pinned bulk SHA and XML; all are Commander-legal normal single-face cards.
- Copy from / differences: copied `WhenSelfDies` trigger shapes and simple effects from Symbiote Spawn (`LoseLife(Fixed(2), EachOpponent)`), Serendib Efreet (`DamagePlayer(amount: 2)`), Malcator's Watcher (`Draw(count: 1)` adapted to two), Fear of Lost Teeth (`DamageTarget` on dies) and Cackling Imp (`TargetPlayerLosesLife` target player); Blistergrub's Swampwalk uses Whispering Shade's `Evasion::Landwalk`. Each card's printed cost, P/T, type line, target scope and effect count match the pinned source; Bogardan Firefiend has one required creature target; Infectious Host has one required any-player target.
- Reused evidence: existing dies draw/life-loss/damage and Evasion primitive tests plus the q183 revalidation precedent; no new typed contract or shared-test change.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface; existing trigger/target/zone/life/draw display paths only).

## Implementation

Seven handwritten direct-RON definitions, each with one `triggered_01` (`WhenSelfDies`) and the printed single effect. Blistergrub adds `evasions: [Landwalk(land_subtype: "Swamp")]` on line 1 and its dies trigger on line 2; all other cards have their trigger on line 1. Review maps: `tricerules/tricerules-cards/authoring/review-maps/{tattered_mummy,blistergrub,sell-sword_brute,smoldering_efreet,youthful_scholar,bogardan_firefiend,infectious_host}.json`.

## Rules and rulings

CR 700.4/603.6c and 608.2h (dies trigger looks back in time), 702.14a-c (landwalk), 115.1/601.2c (targets for Bogardan Firefiend and Infectious Host), 119.3 (life loss), 120.3 (damage to controller), 121.1 (draw two) and 608.2c/b (instruction order and stale targets).

Pinned rulings disposition:
- Tattered Mummy 2018-07-13 (Two-Headed Giant opponent team loses 4 life): N/A — the engine's player-set model has no shared 2HG team life total; the scenario exercises each opponent in a three-player game (`q184_dies_simple_effects_use_controller_scope_in_three_players`).
- Tattered Mummy 2018-07-13 (life 0 at the same time as lethal damage loses before the trigger goes on the stack): shared engine state-based loss ordering, not card-specific; no dedicated card scenario.
- Bogardan Firefiend 2004-10-04 (must choose a target creature even if you are the only player with creatures): EXERCISED — own creature is targeted legally when it is the only creature, and no legal target leaves the mandatory trigger unstacked (`q184_dies_simple_targeted_cards_choose_printed_targets`).

## Evidence

- Intended red: `build/campaign/queue-v184/evidence/q184-red-canaries.log` (exit 101), 6/6 `MissingCard`; includes Sell-Sword Brute (simplest) and Bogardan Firefiend (hardest).
- Simplest canary green: `evidence/q184-green-simplest-2.log` (exit 0), 1/1 `q184_canary_dies_simple_simplest_sell_sword_brute`.
- Hardest canary green: `evidence/q184-green-hardest-2.log` (exit 0), 1/1 `q184_canary_dies_simple_hardest_bogardan_firefiend`.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 21/21 tests in `q184_batch_a`, including exact-cost/body casts; untargeted printed effects; controller scope in two and three players for each-opponent and controller-directed effects; Bogardan Firefiend own/opponent target and no-legal-target paths; Infectious Host opponent/self target and creature rejection; stale-target fizzle; exile-is-not-dying for all seven; shared underfunded atomic rejection.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 tests including identities, exact printed shapes (including Swampwalk) and fingerprints.
- Preparation: `evidence/evidence-preparation.log` (exit 0); metadata refresh `evidence/metadata-refresh.log` (exit 0); no unrelated drift; `git diff --check` passed at freeze.
- Independent review round 1 of `round1-review-bundle-q184-02-dies-simple-effects` (bundle SHA-256 `77777d0bd22f139d3cd11ff7834722413e1f40c62f0477b9e094dbc6b30acfbf`): **approved for reviewed semantics**, no blocking defects or missing evidence. Non-blocking observation recorded: individual simplest/hardest canary logs predate the final 21-test tree; final canary and preparation logs cover the frozen 26-test set.
- Final batch gate: `verify-17712eb6-8861-4e7d-8e3a-781d432b6620` PASS exit 0 via `build/campaign/run-final-gate.sh` on the reviewed committed tree `88921acf4940e2afb07f9a66a7cb786297aae9de`, one combined full gate covering `q184-01-attack-flying-grant`..`q184-03-etb-team-pump-and-keywords` (18 cards): Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite. **14,372 passed / 0 failed / 1 ignored across 21 suites** (the 14,346 q183 baseline plus 26 new q184 tests: 21 scenario, 5 registry). Logs: `build/campaign/queue-v184/evidence/batch-gate.log` / `batch-gate.exit` and `build/verification-logs/verify-17712eb6-8861-4e7d-8e3a-781d432b6620/summary.json`. Product commit `88921acf4940e2afb07f9a66a7cb786297aae9de`; pushed to `origin/card-campaign`; remote matched that SHA.
