# q197-02-return-to-hand-creatures (4 cards)

Queue-v197 family 2 (multi-clause composition, 4 cards). All four are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v197/families/q197-02-return-to-hand-creatures/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v197/revalidation.tsv`
(4 PASS). Pinned ruling counts: Fleeting Image 0, Sliptide Serpent 0, Noggle Bridgebreaker 0,
Stonecloaker 2 (both 2021-03-19).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Fleeting Image | 623f3efb-5431-42d4-98aa-9caac40e4e83 | Flying / {1}{U}: Return this creature to its owner's hand. | `tricerules/tricerules-cards/data/fleeting_image.ron`; `authoring/review-maps/fleeting_image.json` |
| Sliptide Serpent | 25ae99c5-83b7-428d-b049-8ad40e250696 | {3}{U}: Return this creature to its owner's hand. | `.../data/sliptide_serpent.ron`; `.../review-maps/sliptide_serpent.json` |
| Noggle Bridgebreaker | d7e127e4-56fd-4116-9c1a-421beab58e5c | When this creature enters, return a land you control to its owner's hand. | `.../data/noggle_bridgebreaker.ron`; `.../review-maps/noggle_bridgebreaker.json` |
| Stonecloaker | b2d597f4-162f-4adc-9dc9-6d44815b7a68 | Flash / Flying / When this creature enters, return a creature you control to its owner's hand. / When this creature enters, exile target card from a graveyard. | `.../data/stonecloaker.ron`; `.../review-maps/stonecloaker.json` |

## Typed semantics and shipped analogues

- **Fleeting Image**: 2/1 Illusion for `{2}{U}` with `keywords: [Flying]`; activated line 2
  `[Mana("{1}{U}")]` → `ReturnToOwnersHand(subject: Source)` (Crystal Seer analogue). CR 702.9a-b,
  602.1/602.2, 118.3 and 400.7/608.2h. No pinned ruling.
- **Sliptide Serpent**: 4/4 Serpent for `{4}{U}{U}`; activated line 1 `[Mana("{3}{U}")]` →
  `ReturnToOwnersHand(subject: Source)` (Crystal Seer analogue). CR 602.1/602.2, 118.3 and
  400.7/608.2h. No pinned ruling.
- **Noggle Bridgebreaker**: 4/3 Noggle Rogue for `{2}{U/R}{U/R}` (both hybrid symbols parse as
  `Hybrid(Blue, Red)`); triggered line 1 `WhenSelfEntersBattlefield` runs the two-step program
  `ChoosePermanents(filter AnyPermanent controller You permanent_types [Land], min 1, max 1)` then
  `ReturnToOwnersHand(subject: PreviousEffectObject)` (Azorius Chancery non-targeted
  choose-and-return analogue). CR 603.6a, 603.3d/608.2c-d, 400.7, 107.4e and 400.3. No pinned
  ruling.
- **Stonecloaker**: 3/2 Gargoyle for `{2}{W}` with `keywords: [Flash, Flying]`; two
  `WhenSelfEntersBattlefield` triggers: line 3 non-targeted `ChoosePermanents(Creature controller
  You, min 1, max 1)` then `ReturnToOwnersHand(PreviousEffectObject)` (Horned Kavu/Azorius Chancery
  analogue), and line 4 targeted `MoveGraveyardCards(filter owner AnyPlayer, destination Exile)`
  with one 1/1 graveyard-card target group (Withered Wretch analogue). CR 702.8a, 702.9a-b,
  603.6a, 603.3b, 115.1d/608.2c-d, 400.7, 406.2/701.7b and 608.2b. Both pinned 2021-03-19 rulings
  are dispositioned:
  1. You may return Stonecloaker itself as its first triggered ability resolves; if you don't
     control any other creature you must return it — **exercised** by the alone test asserting the
     only candidate is Stonecloaker and it returns to hand, and by the multi-creature tests where
     its own object is an offered legal choice.
  2. The first triggered ability doesn't target any creature, so no player may act between choosing
     and returning it — **exercised** by the resolution-time `ChoosePermanents` program parking a
     `ChoiceKind::PermanentObjects` choice and returning the chosen exact object with no target
     prompt or intervening priority; both trigger orderings resolve the program cleanly.

No new typed contract, primitive, keyword or presentation shape was added. The family has no new
private hidden-zone or interactive surface beyond shared zone-return/ETB/program/graveyard-exile
behavior; manual/GUI acceptance is **N/A**.

## Actual-card evidence

- `q197_canary_return_simplest_fleeting_image`: casts for `{2}{U}`, is a 2/1 Flying Illusion, and
  pays `{1}{U}` to return itself to its owner's hand.
- `q197_canary_return_hardest_stonecloaker`: casts for `{2}{W}` with Flash/Flying, orders both ETB
  triggers, returns a chosen controlled creature without targeting, and exiles a target graveyard
  card while leaving a bystander graveyard card.
- `q197_self_bounce_cards_cast_return_and_rejections`: Fleeting Image and Sliptide Serpent cast at
  exact printed costs and bodies (Flying only on Image), reject underfunded/missing-color and
  foreign activations atomically, fizzle when the source leaves before resolution (staying in the
  graveyard), then return to hand and recast cleanly as the printed creature.
- `q197_noggle_bridgebreaker_hybrid_cost_and_land_return_paths`: all three `{2}{U/R}{U/R}` hybrid
  payment mixes pay exactly and return a sole controlled land; candidate scope offers only the
  controller's lands, excludes an opponent's land, rejects selecting the opponent's land; no-land
  case resolves with no return or error; a foreign-owned controlled land returns to its owner's
  hand rather than the controller's.
- `q197_stonecloaker_alone_returns_itself_and_flashes`: alone it must return itself while its
  targeted graveyard trigger still exiles; Flash allows casting on the opponent's upkeep with
  both triggers resolving.
- `q197_stonecloaker_order_exile_scope_stale_and_validation`: both trigger placement orders
  resolve, an own-graveyard card is a valid target, non-graveyard permanent and player targets are
  each rejected while the prompt stays pending, and a stale graveyard target (moved to hand before
  resolution) fizzles while the return trigger still resolves.
- `q197_all_cards_reject_underfunded_casts_atomically`: shared 14-card cast matrix.

Registry: `q197_batch_identity_matches_the_pinned_bulk`,
`q197_cards_fingerprint_match_pinned_oracle_text`, and `q197_return_to_hand_shapes` assert exact
printed identity, fingerprints, both activated self-return shapes, Noggle's choose-and-return
program and Noggle's hybrid cost/colors, and Stonecloaker's Flash/Flying plus both ETB triggers.

## Presentation and evidence

Review maps cover every normalized Oracle line with exact typed paths; no `Fallback`, no token
dependencies. Four fingerprint rows match pinned normalized text. Intended red canary
`build/campaign/queue-v197/evidence/20261219-003341-818-q197-red-canary.log` (cargo test exit 101;
wrapper `red-canary.exit` records 1, including the Fleeting Image and Stonecloaker canaries as
missing-card failures); green canary
`build/campaign/queue-v197/evidence/20261219-004204-059-q197-green-canary.log` (exit 0, 6/6).
Focused scenario `build/campaign/queue-v197/evidence/20261219-012751-360-q197-scenario-tests.log`
(pre-fix, exit 0, 21/21) and post-review-fix
`build/campaign/queue-v197/evidence/20261219-015858-825-q197-scenario-tests.log` (exit 0, 21/21);
focused registry `build/campaign/queue-v197/evidence/20261219-013507-069-q197-registry-tests.log`
(exit 0, 5/5). Preparation `prepare-card-batch-0acbe6e6-6dd0-4dae-854c-3865b285e023` /
`card-evidence-3fc4a1a1-dc05-44f9-ab0d-69b3588b4a5c` (pre-fix) and post-review-fix
`prepare-card-batch-e451f7e8-80b6-4949-a06f-178a0247fb86` /
`card-evidence-c389bf03-e9ca-49c3-a1d2-6477600c6901` (exit 0: format, canonical IDs, conformance,
all 26 focused tests, authoring lint, 14 maps with executable references, idempotent Refresh).
Metadata Refresh `card-data-cb9ab306-9701-40d1-87b2-673eda6379e1` (initial
`card-data-b36c7252-baa0-489e-aac5-33c34dd5bc7f`) added 14 batch fingerprint rows and 14 checklist
flips (7238 → 7252 full, 8 partial unchanged), no unrelated drift. `git diff --check` passed at
freeze.

## Review and delivery

Round 1 frozen bundle SHA-256 `ab5ef65b85d57b1391d209795816abf9a4bc43bffcd1aa386acd0a4edd02164f`:
**changes required** for one missing required illegal-target evidence path — Stonecloaker's
targeted graveyard-exile trigger rejected a permanent target but not a player target
(`q197_stonecloaker_order_exile_scope_stale_and_validation`), despite the family record claiming
both. Fixed by adding an explicit `TargetRefKind::Player` rejection assertion while leaving the
prompt pending; definitions, maps, registry, identities and all other paths were clean.
Non-blocking nit accepted: corrected red-canary wrapper exit wording (`red-canary.exit` = 1;
cargo test error 101). Post-fix focused scenario and preparation logs are cited above. Round 2
delta review (`round2-delta-review-bundle-q197-02-return-to-hand-creatures`, bundle SHA-256
`dfc802c40de1cac27f851567619483c12e5d2573074d46723097ecb295fb8885`): **approved for reviewed
semantics (delta)**, no blocking defects or missing delta evidence; only the scenario test file,
the q197-02 record and new evidence files changed, with all definitions/maps/registry/identity
files byte-identical. No further review round was requested. Combined batch gate passed.

Final combined batch gate on the unchanged committed product tree `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5`
via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-2b05aee7-6538-47dc-a90c-60507802b530` PASS exit 0:
  `build/campaign/queue-v197/evidence/gate-batch-v197.log` / `.exit`, summary
  `build/verification-logs/verify-2b05aee7-6538-47dc-a90c-60507802b530/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,670 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,644 q196 baseline plus 26 new q197 tests: 21 scenario, 5 registry).
  The combined gate covers `q197-01-artifact-utility`,
  `q197-02-return-to-hand-creatures` and `q197-03-activated-creature-abilities` (14 cards).
  Product commit `2624aea3eb034d70fbe6cdf90ab7340f9cad13c5` was pushed to
  `origin/card-campaign`; `git ls-remote` verified that remote SHA. Manual/GUI acceptance:
  **N/A** (shared engine surfaces only; no new interactive, networking, privacy or
  physical-identity path).
