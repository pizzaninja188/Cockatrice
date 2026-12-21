# q201-02-aura-modifiers (5 cards)

Queue-v201 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face Auras verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v201/families/q201-02-aura-modifiers/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v201/revalidation.tsv`
(5 PASS). All five have 0 pinned rulings.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Crippling Blight | e365699a-bd77-473f-86b0-4e1ba0371cdc | Enchant creature / Enchanted creature gets -1/-1 and can't block. | `tricerules/tricerules-cards/data/crippling_blight.ron`; `authoring/review-maps/crippling_blight.json` |
| Cagemail | fe1f40fe-011b-4686-b865-fed00c56d30a | Enchant creature / Enchanted creature gets +2/+2 and can't attack. | `tricerules/tricerules-cards/data/cagemail.ron`; `authoring/review-maps/cagemail.json` |
| Maniacal Rage | b5dbb212-0399-475b-a831-921f7c76cdc4 | Enchant creature / Enchanted creature gets +2/+2 and can't block. | `tricerules/tricerules-cards/data/maniacal_rage.ron`; `authoring/review-maps/maniacal_rage.json` |
| Serra's Embrace | 6d6ba936-4a15-4c40-aaa6-71605fb732d1 | Enchant creature / Enchanted creature gets +2/+2 and has flying and vigilance. | `tricerules/tricerules-cards/data/serras_embrace.ron`; `authoring/review-maps/serras_embrace.json` |
| Zephid's Embrace | 2f8b07ef-9d00-4eb6-a395-b5033aa3f80e | Enchant creature / Enchanted creature gets +2/+2 and has flying and shroud. | `tricerules/tricerules-cards/data/zephids_embrace.ron`; `authoring/review-maps/zephids_embrace.json` |

## Typed semantics and shipped analogues

- **Crippling Blight** (`{B}`): `AuraAttach()` on a creature; one `AttachedModifier` with
  `delta_power: -1`, `delta_toughness: -1`, `restriction: (cant_block: true)`.
- **Cagemail** (`{1}{W}`): same Aura shape with `delta_power: 2`, `delta_toughness: 2`,
  `restriction: (cant_attack: true)`.
- **Maniacal Rage** (`{1}{R}`): same shape with `delta_power: 2`, `delta_toughness: 2`,
  `restriction: (cant_block: true)`.
- **Serra's Embrace** (`{2}{W}{W}`): same shape with `delta_power: 2`, `delta_toughness: 2`,
  `keywords: [Flying, Vigilance]`.
- **Zephid's Embrace** (`{2}{U}{U}`): same shape with `delta_power: 2`, `delta_toughness: 2`,
  `keywords: [Flying, Shroud]`.

Every definition reuses the reviewed Aura AttachedModifier shapes: Demotion / Pacifism / Arrest
for combat restriction flags, Oakenform and Weakness for attached P/T deltas, and Flight /
Candlelight Vigil / Protective Bubble for attached keyword grants. CR 303.4 (Aura enchant and
attachment), 508.1d/509.1b (attack/block restrictions), 613.1f (layer 6 keyword grants), 613.4c
(layer 7c attached P/T modifier), 702.9a-b (flying), 702.20 (vigilance), 702.18 (shroud) and
704.5m (unattached Aura cleanup). No new typed contract, primitive or keyword was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q201_batch_a.rs`; registry module
`tricerules/tricerules-cards/tests/q201_batch_a.rs`, both registered in the existing harnesses.

- `q201_canary_auras_simplest_crippling_blight_shrinks_and_blocks_blocking`: actual exact `{B}`
  cast and attachment, printed -1/-1, `Can't block` label, and combat rejection of the enchanted
  blocker.
- `q201_canary_auras_hardest_zephids_embrace_grants_flying_shroud_and_pump`: actual exact
  `{2}{U}{U}` cast, +2/+2, flying and shroud; both controller and opponent targeted Unsummon casts
  rejected by shroud with no mana spent, card retained and empty stack.
- `q201_aura_modifiers_each_card_applies_printed_stats_keywords_and_restrictions`: all five
  actual Auras cast and attached; exact P/T modifier, keyword grants and restriction labels on the
  enchanted creature only; bystander and opponent creatures unchanged.
- `q201_aura_modifiers_reject_noncreature_targets_and_fizzle_stale_targets`: all five reject a
  land target without spending mana, and fizzle into their owner's (not target controller's)
  graveyard when the creature target leaves before resolution.
- `q201_aura_modifiers_cast_costs_and_underfunded_rejections`: all five exact casts and
  underfunded rejections.
- `q201_aura_modifiers_apply_combat_restrictions_and_remove_when_aura_leaves`: Cagemail blocks
  attacker declaration while an unrestricted creature may still attack; Crippling Blight and
  Maniacal Rage reject blocking; all five Auras lose P/T, keyword and restriction effects when
  exiled by Revoke Existence.
- Registry `q201_batch_identity_matches_the_pinned_bulk`,
  `q201_cards_fingerprint_match_pinned_oracle_text`, and
  `q201_aura_modifiers_match_printed_shapes` assert exact identities, costs, Aura types,
  `AuraAttach` target filter, attached deltas, keyword vectors, restriction flags and line-2
  presentation.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v201/evidence/20261219-120025-106-q201-red-canary.log`
  (wrapper exit 1; six canaries failed with `MissingCard` before RON admission).
- Green canary logs: `build/campaign/queue-v201/evidence/20261219-121353-868-q201-green-canaries-simplest.log`,
  `20261219-122338-917-q201-green-canaries-simplest-auras.log`,
  `20261219-122339-758-q201-green-canaries-simplest-anthems.log` and
  `20261219-122357-043-q201-green-canaries.log` (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v201/evidence/20261219-124440-973-q201-scenario-tests.log`
  (exit 0, 17/17) and focused registry
  `build/campaign/queue-v201/evidence/20261219-125819-867-q201-registry-tests.log`
  (exit 0, 5/5). Final preparation batch summary
  `build/campaign/queue-v201/evidence/20261219-132438-089-q201-prepare.log` (exit 0:
  formatting, canonical IDs, conformance, 22 focused tests, authoring lint, 20 direct-RON maps
  with executable references, refresh and refreshed checklist validation). Metadata refresh
  `card-data-8f9fb30f-e890-4d7e-bcec-9395d1ecfa3a` (idempotent during preparation;
  `20261219-125441-270-q201-refresh-metadata.log` is the initial refresh) added the 20 batch
  fingerprint rows and 20 checklist flips; no unrelated drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `66883c8d538259286d41ab4f21d11eb7b706534e34d5e2892ad0b17f0ab5b09c`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Non-blocking optional nits
  (an in-test positive blocker control in the block-rejection loop and asserting opposing
  keyword absence alongside opposing P/T) were deferred as optional polish after green; no
  review round was reopened.
- Combined final batch gate on the unchanged committed product tree
  `9f8a8311a15468062d5fefad18a8dbaf52b72ee7` via `build/campaign/run-final-gate.sh`:
  passing gate `verify-0ac9776e-9130-4ee0-b168-619f6ff02b48` PASS exit 0
  (`build/campaign/queue-v201/evidence/20261220-202037-511-gate-batch-v201.log`, summary
  `build/verification-logs/verify-0ac9776e-9130-4ee0-b168-619f6ff02b48/summary.json`). Git diff check, Card Data Check and dependency boundary, every package format
  check, all-target Clippy and the full Rust suite passed: **14,761 passed / 0 failed / 1 ignored
  across 21 suites**. The combined gate covers `q201-01-subtype-anthem-lords`,
  `q201-02-aura-modifiers` and `q201-03-toughness-anthems` (20 cards). Product commit
  `9f8a8311a` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA
  `9f8a8311a15468062d5fefad18a8dbaf52b72ee7`. Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive,
  networking, privacy or physical-identity path).
