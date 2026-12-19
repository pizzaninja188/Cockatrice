# q199-01-additional-cost-or-pay (5 cards)

Queue-v199 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v199/families/q199-01-additional-cost-or-pay/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v199/revalidation.tsv`
(5 PASS). Pinned ruling counts: Bayou Groff 2, Lightning Axe 1, Morkrut Behemoth 0, Lash of the
Balrog 2, Silence the Echo 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Bayou Groff | e83b2790-3cec-429c-a65d-6f4c7d025d37 | As an additional cost to cast this spell, sacrifice a creature or pay {3}. | `tricerules/tricerules-cards/data/bayou_groff.ron`; `authoring/review-maps/bayou_groff.json` |
| Lightning Axe | 81b90905-fbc0-426a-a084-c3300533abb4 | As an additional cost to cast this spell, discard a card or pay {5}. / Lightning Axe deals 5 damage to target creature. | `.../data/lightning_axe.ron`; `.../review-maps/lightning_axe.json` |
| Morkrut Behemoth | 76c2571d-7d45-4c7a-99d1-302e2b26f8f6 | As an additional cost to cast this spell, sacrifice a creature or pay {1}{B}. / Menace | `.../data/morkrut_behemoth.ron`; `.../review-maps/morkrut_behemoth.json` |
| Lash of the Balrog | 66499407-3ad2-464b-bbfe-95d860f53616 | As an additional cost to cast this spell, sacrifice a creature or pay {4}. / Destroy target creature. | `.../data/lash_of_the_balrog.ron`; `.../review-maps/lash_of_the_balrog.json` |
| Silence the Echo | 43654381-c55c-4d6d-abfd-12932ceb5a4a | As an additional cost to cast this spell, sacrifice a creature or planeswalker or pay {3}. / Destroy target creature or planeswalker. | `.../data/silence_the_echo.ron`; `.../review-maps/silence_the_echo.json` |

## Typed semantics and shipped analogues

- **Bayou Groff**: `Creature — Plant Dog` for `{1}{G}`, 5/4. Its single `cast_cost_groups` entry
  `additional_cost` (line 1, min 1, max 1) offers `SacrificePermanent` filtering a creature you
  control (`sacrifice_creature`) then `Mana("{3}")` (`pay_three_generic`), each `AdditionalPayment`.
  Copy of Spark Harvest's filtered-sacrifice plus fixed-mana announced cost group (CR 118.8,
  601.2b/f-h, 701.21, 202.3); no other clause.
- **Lightning Axe**: `Instant` for `{R}`, mana value 1. Its announced cost group (line 1) offers
  `DiscardCard` (`discard_card`) then `Mana("{5}")` (`pay_five_generic`). Line 2 is
  `DamageTarget(amount: Fixed(5), target: Creature)` with one mandatory creature target
  (`TargetingDef`, min 1 max 1, effect indices [0]). Copy of Pumpkin Bombardment/Bitter Triumph's
  discard-card option + Spark Harvest's fixed mana alternative and Shock's creature damage (CR
  118.8, 601.2b/f-h, 701.16, 120.3, 115.1/601.2c, 608.2b, 202.3).
- **Morkrut Behemoth**: `Creature — Zombie Giant` for `{4}{B}`, 7/6, `keywords: [Menace]`. Cost
  group (line 1) offers `sacrifice_creature` then `Mana("{1}{B}")` (`pay_one_black`). Copy of
  Spark Harvest's sacrifice-or-mana shape and the printed Menace keyword (CR 118.8, 601.2b/f-h,
  701.21, 702.111a-b, 509.1b).
- **Lash of the Balrog**: `Sorcery` for `{B}`, mana value 1. Cost group (line 1) offers
  `sacrifice_creature` then `Mana("{4}")` (`pay_four_generic`). Line 2 is
  `Destroy(Chosen(Creature))` with one mandatory creature target (Bone Splinters analogue; CR
  701.8, 115.1/601.2c, 608.2b).
- **Silence the Echo**: `Sorcery` for `{1}{B}`, mana value 2. Cost group (line 1) offers one
  `SacrificePermanent` option (`sacrifice_creature_or_planeswalker`) whose `any_of` filter is a
  creature you control OR a planeswalker you control, then `Mana("{3}")` (`pay_three_generic`).
  Line 2 is `Destroy(Chosen(AnyPermanent permanent_types: [Creature, Planeswalker]))` with one
  mandatory creature-or-planeswalker target. Copy of Powerstone Fracture/Spark Harvest and
  Deadly Derision (CR 118.8, 601.2b/f-h, 701.21, 701.8, 306.2, 115.1/601.2c, 608.2b).

No new typed contract, primitive, keyword or presentation shape was added. Maps cover every raw
printed line and reference the exact option, targeting and effect paths; no tokens are
referenced. Manual/GUI acceptance is **N/A** (shared engine surfaces only).

## Pinned rulings disposition

- **Bayou Groff (2, 2021-04-16)**:
  1. "Players can respond to Bayou Groff only after it's been cast and all its costs have been
     paid. No one can try to destroy the creature you sacrificed to stop you from casting this
     spell or to make it cost more mana." — **exercised** by
     `q199_canary_additional_simplest_bayou_groff`, which asserts the sacrifice is in its owner's
     graveyard while Bayou Groff is a stack object.
  2. "You must sacrifice exactly one creature or pay an extra {3} to cast this spell; you can't
     cast it without paying one of those costs, and you can't pay either multiple times." —
     **exercised** by the same test: no-option and two-option casts are rejected atomically, and
     the mana branch consumes `{1}{G}` plus exactly `{3}`.
- **Lightning Axe (1, 2021-03-19)**: "The mana value of Lightning Axe is 1, no matter which
  additional cost you paid." — **exercised** by
  `q199_additional_cost_lightning_axe_discard_and_pay_five` (printed mana value asserted 1 on the
  discard-card cast and on the definition) and by registry identity assertions.
- **Morkrut Behemoth (0)**: no pinned ruling.
- **Lash of the Balrog (2, 2023-06-16)**:
  1. "Players can respond to Lash of the Balrog only after it's been cast and all its costs have
     been paid..." — **exercised** by `q199_additional_cost_lash_of_the_balrog_destroy_and_costs`:
     the sacrificed creature is in the graveyard while the spell is on the stack.
  2. "You must sacrifice exactly one creature or pay an extra {4} to cast this spell; you can't
     cast it without paying one of those costs, and you can't pay either multiple times." —
     **exercised** by the same test: no option and doubled selections are rejected, and the mana
     branch pays `{B}` plus exactly `{4}`.
- **Silence the Echo (0)**: no pinned ruling.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q199_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q199_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q199_canary_additional_simplest_bayou_groff`: sacrifice and mana branches, exact costs and
  receipts, 5/4 body, no-option/two-option/opponent-creature/own-artifact sacrifice and
  underfunded rejections.
- `q199_canary_additional_hardest_silence_the_echo`: all six cost/target combinations (creature
  sacrifice / planeswalker sacrifice / pay `{3}` crossed with creature and planeswalker targets),
  exact `{1}{B}` + `{3}` mana branch, land/player target rejections, own-artifact and opponent
  creature/planeswalker sacrifice rejections and stale-target fizzle with paid cost retained.
- `q199_additional_cost_lightning_axe_discard_and_pay_five`: discard and `{5}` branches, exact
  damage 5, mana value 1 ruling, self-discard/two-option/land/player/underfunded rejections, stale
  target fizzle.
- `q199_additional_cost_morkrut_behemoth_costs_and_body`: sacrifice and `{1}{B}` branches, 7/6
  Menace body, opponent/artifact/underfunded/two-option rejections.
- `q199_combat_restrictions_menace_and_three_or_more_blockers`: actual Morkrut Behemoth Menace
  rejects one blocker and accepts two.
- `q199_additional_cost_lash_of_the_balrog_destroy_and_costs`: sacrifice and `{4}` branches,
  destroy target, land/player/opponent-creature/own-artifact sacrifice/two-option/underfunded rejections and stale-target fizzle.
- `q199_all_cards_reject_underfunded_casts_atomically`: shared 15-card underfunded-cast matrix.
- Registry `q199_batch_identity_matches_the_pinned_bulk`,
  `q199_cards_fingerprint_match_pinned_oracle_text`, `q199_additional_cost_or_pay_shapes` assert
  exact printed identity, fingerprints, group min/max/order, option kinds/filters/costs, effects,
  targeting and Menace.

## Evidence and delivery

- Canaries: simplest Bayou Groff and hardest Silence the Echo were red before RON admission
  (`build/campaign/queue-v199/evidence/20261219-053446-111-q199-red-canary.log`, wrapper exit 1,
  6/6 canaries MissingCard) and green after canary RONs
  (`build/campaign/queue-v199/evidence/20261219-054410-974-q199-green-canary.log`, exit 0, 6/6).
- Focused scenario tests `build/campaign/queue-v199/evidence/20261219-070139-012-q199-scenario-tests.log`
  (exit 0, 18/18); focused registry tests
  `build/campaign/queue-v199/evidence/20261219-070850-036-q199-registry-tests.log` (exit 0, 5/5).
- Preparation `prepare-card-batch-baf9a8f7-2790-43f8-ad28-6a1ebe264361` /
  `card-evidence-86c875c7-bf96-4522-89a9-ff1451a089df` (exit 0: formatting, canonical IDs,
  conformance, all 23 focused tests, authoring lint, 15 maps with executable references,
  idempotent Refresh); summary
  `build/campaign/queue-v199/evidence/20261219-070920-338-q199-prepare.log`.
- Metadata Refresh: initial `card-data-b1bbfb59-f84c-4235-b73e-50897f369cc2` and idempotent
  preparation `card-data-003bcb41-7e35-4dfb-951a-5836e46d4ae1`: 15 fingerprint rows,
  15 checklist flips, implemented count 7263 -> 7278 full (8 partial unchanged); no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `9569c0f141f351eb5a1d52b8a3cca84255064eda85ccb12cd9d19666c70be0d6`: **changes required**
  (freeze script bundled q198 test paths; missing Silence cost/target combinations and
  Bayou/Lash/Silence sacrifice-filter illegal paths).
- Round 2 delta bundle SHA-256
  `42ec7813bc2a2984cbb7e7738f1e365b18845b65f3f31cd5fda937d7cb6896b7`: **approved for reviewed
  semantics**, no blocking defects or missing required evidence. Accepted evidence/wording-only
  nits fixed without another review: family-record test descriptions updated to list the added
  Bayou artifact and Silence six-combination/invalid-sacrifice coverage; map wording tightened
  from opponent-permanent to opponent creature/planeswalker sacrifices; pre-fix round-1 bundle
  files on disk were overwritten during re-freeze, with original hash/findings retained in
  `delta-review-brief.md` and the round-2 bundle.
- Combined final batch gate on the unchanged committed product tree
  `457418922ed6ab18eabe14d834613e9e15e45abd` via `build/campaign/run-final-gate.sh`:
  passing combined gate `verify-c5fb0543-4f07-473d-955a-29eb4036d9b5` PASS exit 0
  (`build/campaign/queue-v199/evidence/gate-batch-v199.log` / `.exit`, summary
  `build/verification-logs/verify-c5fb0543-4f07-473d-955a-29eb4036d9b5/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check, all-target
  Clippy and the full Rust suite passed: **14,716 passed / 0 failed / 1 ignored across 21
  suites** (the 14,693 q198 baseline plus 23 new q199 tests: 18 scenario, 5 registry). The
  combined gate covers `q199-01-additional-cost-or-pay`, `q199-02-typecycling-riders` and
  `q199-03-regenerate-auras` (15 cards). Product commit
  `457418922ed6ab18eabe14d834613e9e15e45abd` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
