# q203-03-sacrifice-seals (4 cards)

Queue-v203 family 3 (simple single-primitive cohort, 4 cards). All four are Commander-legal normal
single-face Enchantments verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v203/families/q203-03-sacrifice-seals/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v203/revalidation.tsv` (4 PASS).
Pinned ruling counts: Seal of Doom 0; Seal of Cleansing 1; Seal of Primordium 2; Seal of Removal 1.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Seal of Doom | 71d54ba3-91fe-4a14-8b99-c284b4c75013 | Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated. | `tricerules/tricerules-cards/data/seal_of_doom.ron`; `authoring/review-maps/seal_of_doom.json` |
| Seal of Cleansing | a75dbe70-7e3e-446f-9a76-9fbb414f2e7c | Sacrifice this enchantment: Destroy target artifact or enchantment. | `tricerules/tricerules-cards/data/seal_of_cleansing.ron`; `authoring/review-maps/seal_of_cleansing.json` |
| Seal of Primordium | f14dbb39-c9f9-4f64-b22a-38dba28f5b1e | Sacrifice this enchantment: Destroy target artifact or enchantment. | `tricerules/tricerules-cards/data/seal_of_primordium.ron`; `authoring/review-maps/seal_of_primordium.json` |
| Seal of Removal | f0801029-bcf7-4bdb-84bf-e88dcaa9dc03 | Sacrifice this enchantment: Return target creature to its owner's hand. | `tricerules/tricerules-cards/data/seal_of_removal.ron`; `authoring/review-maps/seal_of_removal.json` |

## Typed semantics and shipped analogues

All four are keywordless Enchantments with one `activated_01` ability whose only cost is
`SacrificeSelf` (no mana, no tap) and whose single `Chosen` target group is exactly `1..1`:

- **Seal of Doom** (`{2}{B}`): `DestroyPreventingRegeneration(subject: Chosen((kind: Creature,
  not_color: Some(Black))))`, prompt "Choose target nonblack creature". Copy of Dark Banishing's
  nonblack destruction with Flesh to Dust's cannot-be-regenerated contract.
- **Seal of Cleansing** (`{1}{W}`) and **Seal of Primordium** (`{1}{G}`): `Destroy(subject:
  Chosen((any_of: Some([(kind: AnyPermanent, permanent_types: [Artifact]), (kind: AnyPermanent,
  permanent_types: [Enchantment])]))))`, prompt "Choose target artifact or enchantment". Copy of
  Naturalize's artifact-or-enchantment union Destroy (non-modal).
- **Seal of Removal** (`{U}`): `ReturnToOwnersHand(subject: Chosen((kind: Creature)))`, prompt
  "Choose target creature". Copy of Unsummon's Chosen(Creature) return.

The Enchantment `SacrificeSelf` activation shape copies shipped Seal of Fire and Seal of
Strength. CR 602.1/602.2 (activation), 701.21a (sacrifice as cost), 115.1/601.2c (targets chosen
before costs), 701.8 (destroy), 701.19a-c (can't be regenerated), 105.2/202.2 (nonblack includes
colorless and excludes black for Seal of Doom), 301.1/303.1 (artifact/enchantment card types),
400.3/400.7 (return to owner's hand) and 608.2b (stale target fizzles). No new typed contract,
primitive or keyword was added.

## Pinned rulings disposition

- **Seal of Cleansing (1)** and **Seal of Removal (1)**: both share the pinned 2021-06-18 ruling
  that sacrificing the Seal is the cost to activate its ability, so no player can do anything to
  the Seal to stop the activation. Exercised by
  `q203_seals_sacrifice_is_paid_immediately_and_activation_cannot_be_stopped` (source is in the
  graveyard immediately after activation while the ability remains on the stack and still
  resolves) and by the target/stale tests.
- **Seal of Primordium (2)**: (1) 2004-10-04 ruling — not modal; if the target changes from
  artifact to enchantment or vice versa it still destroys it. Exercised in
  `q203_seals_apply_effects_reject_illegal_targets_and_fizzle_stale` by separate successful
  artifact and enchantment destruction plus same-target artifact→enchantment and
  enchantment→artifact characteristic changes before resolution, all destroyed with bystander
  and source zones preserved; (2) 2017-03-14 ruling — it may target itself, sacrifice as cost,
  and then fizzle; exercised by
  `q203_canary_seals_hardest_seal_of_primordium_self_target_fizzles`.
- Seal of Doom has zero pinned rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q203_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q203_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q203_canary_seals_simplest_seal_of_removal_bounces_target`: exact `{U}` cast, activation
  sacrifices the Seal immediately, target creature returns to its owner's hand on resolution.
- `q203_canary_seals_hardest_seal_of_primordium_self_target_fizzles`: targets itself as an
  enchantment, sacrifices as cost, resolves with no effect on bystanders (pinned ruling).
- `q203_seals_cast_costs_and_underfunded_rejections`: all four exact casts, Enchantment type with
  no P/T or keywords, underfunded cast rejections.
- `q203_seals_apply_effects_reject_illegal_targets_and_fizzle_stale`: Seal of Doom rejects black
  creature and land, destroys green creature through a regeneration shield (shield bypassed),
  destroys a colorless artifact creature (colorless is nonblack), stale target fizzles in hand;
  Seal of Cleansing rejects creature and land, destroys artifact and enchantment in separate
  casts, stale artifact fizzles; Seal of Primordium rejects land and plain creature, destroys
  artifact and enchantment, destroys targets whose characteristics change artifact↔enchantment
  before resolution; Seal of Removal rejects land, bounces creature, returns a P1-owned P0-controlled
  creature to its owner's hand (P1), and its stale target stays in the graveyard while the
  sacrificed source remains in the graveyard and the stack is empty.
- `q203_seals_reject_player_and_empty_targets_without_sacrificing`: all four seals reject empty
  and player target domains without sacrificing the source or changing the stack; Seal of
  Primordium also rejects a plain creature.
- `q203_seals_sacrifice_is_paid_immediately_and_activation_cannot_be_stopped`: each of the four
  moves itself to the graveyard as activation cost while the ability remains on the stack and
  resolves its destroy/return effect.
- Registry tests `q203_batch_identity_matches_the_pinned_bulk`,
  `q203_cards_fingerprint_match_pinned_oracle_text`,
  `q203_sacrifice_seals_match_printed_shapes` assert identities, costs/types/colors, no P/T,
  `SacrificeSelf` costs, typed destroy/return subjects, target filters and prompts.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v203/evidence/20261221-054447-q203-red-canaries.log` (exit 101;
  both seal canaries failed with `MissingCard` before RON admission).
- Green canary `build/campaign/queue-v203/evidence/20261221-061229-q203-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario after review fixes
  `build/campaign/queue-v203/evidence/20261221-084927-q203-scenario-tests.log` (exit 0, 18/18;
  supersedes the pre-review `20261221-061958` 16/16 run); focused registry
  `build/campaign/queue-v203/evidence/20261221-062329-q203-registry-tests.log` (exit 0, 5/5).
- Final preparation batch summary
  `build/campaign/queue-v203/evidence/20261221-085556-q203-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 23 focused exact tests, authoring lint, 14 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7332 -> 7346), no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `ca9db9be95a127bec27a04d2abb3635e614e952c2d0c885ed9717e7921d22075`: **changes required
  (evidence-only)** — definitions/shapes/identities/maps were correct, but actual-card evidence
  lacked colorless Seal of Doom target destruction, Primordium non-modal artifact↔enchantment
  recheck and separate enchantment destruction, Seal of Removal owner-vs-controller destination,
  empty/player-target rejection for all seals, and stale-source graveyard assertion. All fixed in
  the scenario tests and maps; non-blocking CR citation nits fixed in RON comments and record.
  Round-2 delta bundle SHA-256
  `101826415a7c86cc98766a96ad7cd0c210c9571986815a043dd8678f6dca9254`: **changes required
  (evidence-only)** — the new player-target rejection loop used the `target_player` helper, which
  constructs `TargetRefKind::Unspecified` (no engine object 1 exists) instead of
  `TargetRefKind::Player`, so explicit player-target rejection was not actually exercised.
  Accepted as an evidence-only nit and fixed without a third review round by constructing an
  explicit `TargetRefKind::Player` target inline; focused scenario
  `20261221-084927-q203-scenario-tests.log` (exit 0, 18/18) and preparation
  `20261221-085556-q203-prepare.log` (exit 0, 23/23 exact tests plus maps/Refresh) rerun on the
  fixed content.
- Full batch gate on committed product tree `b798a72e7d8bd25d0730c36e8c70ca5d56897870` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe` PASS exit 0
  (`build/campaign/queue-v203/evidence/20261221-091043-q203-gate-batch-v203.log`, summary
  `build/verification-logs/verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe/summary.json`): Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,815 passed / 0 failed / 1 ignored across 21 suites**. The
  full batch gate covers `q203-01-color-anthem-paragons`, `q203-02-attack-trigger-pump-riders` and
  `q203-03-sacrifice-seals` (14 cards). Product commit `b798a72e7` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b798a72e7d8bd25d0730c36e8c70ca5d56897870`. Manual/GUI acceptance: **N/A**.
