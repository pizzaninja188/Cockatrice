# q204-01-aura-return-restrictions (3 cards)

Queue-v204 family 1 (multi-clause composition, 3 cards). All three are Commander-legal normal
single-face Enchantment — Aura cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v204/families/q204-01-aura-return-restrictions/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v204/revalidation.tsv`
(3 PASS). Pinned ruling counts: Cessation 0; Sluggishness 0; Undying Rage 1.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Cessation | a8b3a35e-0172-4f7b-b50f-571e59d7ca5f | Enchant creature / Enchanted creature can't attack. / When this Aura is put into a graveyard from the battlefield, return it to its owner's hand. | `tricerules/tricerules-cards/data/cessation.ron`; `authoring/review-maps/cessation.json` |
| Sluggishness | 39eb4062-68a0-4f64-a9cc-79be87fd8173 | Enchant creature / Enchanted creature can't block. / When this Aura is put into a graveyard from the battlefield, return it to its owner's hand. | `tricerules/tricerules-cards/data/sluggishness.ron`; `authoring/review-maps/sluggishness.json` |
| Undying Rage | 622d783d-4201-4769-8a0f-442b358d8bf1 | Enchant creature / Enchanted creature gets +2/+2 and can't block. / When this Aura is put into a graveyard from the battlefield, return it to its owner's hand. | `tricerules/tricerules-cards/data/undying_rage.ron`; `authoring/review-maps/undying_rage.json` |

## Typed semantics and shipped analogues

Each card has `spell_effect: [AuraAttach()]` (the default `ObjectFilter` is a creature target),
`types: ["Enchantment", "Aura"]`, one `static_01` `AttachedModifier`, and one `triggered_01`
`WhenSelfDies` trigger with
`ReturnTriggeredCard(from: [Graveyard], reference: AbilitySource, destination: Hand)`:

- **Cessation** (`{2}{W}`): `AttachedModifier(restriction: (cant_attack: true))`.
- **Sluggishness** (`{1}{R}`): `AttachedModifier(restriction: (cant_block: true))`.
- **Undying Rage** (`{2}{R}`): `AttachedModifier(delta_power: 2, delta_toughness: 2,
  restriction: (cant_block: true))`.

Copy-from: Rancor's `AuraAttach` + attached modifier + `WhenSelfDies` return shape; Arrest's
`cant_attack` and Demotion's `cant_block` restrictions; Cagemail's combined attached +2/+2 and
`cant_attack` shape (here the printed restriction is `cant_block`). CR 303.4 (Aura enchant and
attachment), 508.1/509.1b (attack/block restrictions), 613.4c (layer-7c attached modifier),
603.6c/603.10a (battlefield-to-graveyard death trigger), 400.7/608.2b (exact return while the
card is still in the graveyard), 704.5m (unattached Aura cleanup) and 115.1a/601.2c (Aura spell
targeting and illegal-target fizzle). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **Undying Rage (1)**: 2022-12-08 — if the target creature is an illegal target by the time
  Undying Rage tries to resolve, it does not resolve and is put into its owner's graveyard from
  the stack rather than from the battlefield, so its last ability won't trigger. Exercised by
  `q204_canary_auras_hardest_undying_rage_modifies_and_fizzles_without_returning` and by the
  all-three fizzle loop `q204_auras_fizzle_from_stack_without_returning_for_all_three`
  (the Aura spell stays in the graveyard and never returns to hand).
- Cessation and Sluggishness have zero pinned rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q204_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q204_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q204_canary_auras_simplest_sluggishness_forbids_blocking_and_returns_to_owner`: exact
  `{1}{R}` cast, Aura attaches, `Can't block` annotation, Disenchant moves the Aura to its owner's
  hand and removes the restriction while the creature stays.
- `q204_canary_auras_hardest_undying_rage_modifies_and_fizzles_without_returning`: exact
  `{2}{R}` cast, +2/+2 and `Can't block`, and the pinned illegal-target fizzle: target removed
  while the Aura is on the stack leaves the spell in the graveyard, unattached and not returned.
- `q204_auras_cast_costs_underfunded_and_illegal_target_rejections`: exact costs, underfunded
  cast rejections with no mana spent/stack empty, and land (noncreature) target rejections for
  all three.
- `q204_auras_enforce_printed_restrictions_and_undying_rage_modifier`: Cessation blocks the
  enchanted creature from attacking while a witness can attack; Sluggishness and Undying Rage
  (cast on an opponent's creature) block it from blocking while only Undying Rage grants +2/+2
  to the enchanted creature and not to a witness.
- `q204_auras_return_after_destruction_or_creature_death_and_owner_hand`: destruction by
  Disenchant, state-based cleanup when the enchanted creature dies to Murder, and owner-vs-
  controller return (Aura controlled by P1 returns to P0 owner's hand).
- `q204_auras_fizzle_from_stack_without_returning_for_all_three`: all three Aura spells fizzle
  from the stack when their target leaves, remaining in the graveyard with no return trigger.
- Registry tests `q204_batch_identity_matches_the_pinned_bulk`,
  `q204_cards_fingerprint_match_pinned_oracle_text` and
  `q204_aura_return_restrictions_match_printed_shapes` assert identity, costs, types, colors,
  color identity, printed AuraAttach, attached modifier, and the full return-trigger shape.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking,
privacy or physical-identity path).

## MTG applicability

All three cards are Commander-legal. CR 303.4 (Aura enchant/attachment), 508.1/509.1b (attack/
block restrictions), 611.3/613.4c (static restrictions and attached P/T modifier), 603.6c/603.10a
(battlefield-to-graveyard death trigger), 400.7/608.2b (exact card return from graveyard),
704.5m (unattached Aura cleanup) and 608.2b (fizzle when the sole target is illegal).

## Evidence

- Red canary `build/campaign/queue-v204/evidence/20261221-101528-q204-red-canaries.log`
  (exit 101; all six batch canaries failed before RON admission).
- Green canary `build/campaign/queue-v204/evidence/20261221-102610-q204-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v204/evidence/20261221-114700-q204-scenario-tests.log`
  (exit 0, 26/26) and focused registry
  `build/campaign/queue-v204/evidence/20261221-120855-q204-registry-tests.log` (exit 0, 5/5).
- Final preparation `build/campaign/queue-v204/evidence/20261221-115407-q204-prepare.log`
  (exit 0: formatting, canonical IDs, conformance, 31 exact focused tests, authoring lint,
  4976 direct-RON maps with executable references, idempotent Refresh and checklist validation;
  logs under `build/verification-logs/prepare-card-batch-0ae09284-3039-4f3e-addd-0c59fa64d25a/`).
- Metadata Refresh added 13 fingerprint rows and 13 checklist flips (7346 -> 7359), no unrelated
  drift.

## Review

- Round 1 frozen bundle SHA-256
  `301c78a6835249af9e926ffa2a683267cc5c3d2239e2b414f895ccfbc83f7de9`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Non-blocking optional
  improvements: none. Pending final full gate was recorded as a root delivery requirement.

## Batch gate and delivery

Full batch gate on committed final tree `3742e09a2b61e2eb0612a0c9293ea8f3af722852` (product
commits `c80be1a33` + `3742e09a2`) via `build/campaign/run-final-gate.sh`: passing gate
`verify-af2c2dba-8bf6-486d-8c48-d4835263bed2` PASS exit 0
(`build/campaign/queue-v204/evidence/20261221-124223-q204-gate-batch-v204.log`, summary
`build/verification-logs/verify-af2c2dba-8bf6-486d-8c48-d4835263bed2/summary.json`): Git diff
check, Card Data Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite passed: **14,846 passed / 0 failed / 1 ignored across 21 suites**. The
full batch gate covers `q204-01-aura-return-restrictions`, `q204-02-self-activated-modifiers` and
`q204-03-activated-surveil-permanents` (13 cards). Product commits were pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`3742e09a2b61e2eb0612a0c9293ea8f3af722852`. Manual/GUI acceptance: **N/A**.
