# q201-01-subtype-anthem-lords (10 cards)

Queue-v201 family 1 (parameter family, 10 cards). All ten are Commander-legal normal single-face
creatures verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v201/families/q201-01-subtype-anthem-lords/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v201/revalidation.tsv`
(10 PASS). Pinned ruling counts: all ten cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Wizened Cenn | b5905ef3-6565-462f-a015-2bb5b5b09eff | Other Kithkin creatures you control get +1/+1. | `tricerules/tricerules-cards/data/wizened_cenn.ron`; `authoring/review-maps/wizened_cenn.json` |
| Chief of the Edge | 636a9364-54a6-4f67-ad96-731646e8bde7 | Other Warrior creatures you control get +1/+0. | `tricerules/tricerules-cards/data/chief_of_the_edge.ron`; `authoring/review-maps/chief_of_the_edge.json` |
| Chief of the Scale | 32e4de02-8437-4ffc-acc9-a3736652d282 | Other Warrior creatures you control get +0/+1. | `tricerules/tricerules-cards/data/chief_of_the_scale.ron`; `authoring/review-maps/chief_of_the_scale.json` |
| Gallows Warden | 06157e34-dbe1-4936-a718-3b1d70726794 | Flying / Other Spirit creatures you control get +0/+1. | `tricerules/tricerules-cards/data/gallows_warden.ron`; `authoring/review-maps/gallows_warden.json` |
| Veteran Armorsmith | fcb34e92-f991-401c-a494-c2919083bf9e | Other Soldier creatures you control get +0/+1. | `tricerules/tricerules-cards/data/veteran_armorsmith.ron`; `authoring/review-maps/veteran_armorsmith.json` |
| Veteran Swordsmith | cc71b6c4-09d4-423b-a134-2f2f2fd7b533 | Other Soldier creatures you control get +1/+0. | `tricerules/tricerules-cards/data/veteran_swordsmith.ron`; `authoring/review-maps/veteran_swordsmith.json` |
| Kobold Taskmaster | 372f2534-25dc-4ff3-9891-31ee42b33345 | Other Kobold creatures you control get +1/+0. | `tricerules/tricerules-cards/data/kobold_taskmaster.ron`; `authoring/review-maps/kobold_taskmaster.json` |
| Kobold Drill Sergeant | a6409aa6-035c-4859-8135-90d34d67f72c | Other Kobold creatures you control get +0/+1 and have trample. | `tricerules/tricerules-cards/data/kobold_drill_sergeant.ron`; `authoring/review-maps/kobold_drill_sergeant.json` |
| Rageblood Shaman | 2608f905-a678-4e40-9e73-cf1c42ec880d | Trample / Other Minotaur creatures you control get +1/+1 and have trample. | `tricerules/tricerules-cards/data/rageblood_shaman.ron`; `authoring/review-maps/rageblood_shaman.json` |
| Sunrise Sovereign | c9abbb90-e3ae-4e7c-87ca-06ebebf65edb | Other Giant creatures you control get +2/+2 and have trample. | `tricerules/tricerules-cards/data/sunrise_sovereign.ron`; `authoring/review-maps/sunrise_sovereign.json` |

## Typed semantics and shipped analogues

- **Wizened Cenn** (`{W}{W}`, 2/2 Kithkin Cleric): one `AnthemPt` with filter
  `controller: YouControl`, `exclude_self: true`, matching `Creature` with `required_subtypes:
  ["Kithkin"]`, `delta_power: 1`, `delta_toughness: 1`.
- **Chief of the Edge** (`{W}{B}`, 3/2 Human Warrior): same `AnthemPt` shape for `Warrior`,
  `delta_power: 1`, `delta_toughness: 0`.
- **Chief of the Scale** (`{W}{B}`, 2/3 Human Warrior): same shape for `Warrior`,
  `delta_power: 0`, `delta_toughness: 1`.
- **Gallows Warden** (`{4}{W}`, 3/3 Spirit, printed Flying): same shape for `Spirit`,
  `delta_power: 0`, `delta_toughness: 1`, with line-2 presentation.
- **Veteran Armorsmith** (`{W}{W}`, 2/3 Human Soldier): same shape for `Soldier`, +0/+1.
- **Veteran Swordsmith** (`{2}{W}`, 3/2 Human Soldier): same shape for `Soldier`, +1/+0.
- **Kobold Taskmaster** (`{1}{R}`, 1/2 Kobold): same shape for `Kobold`, +1/+0.
- **Kobold Drill Sergeant** (`{1}{R}`, 1/2 Kobold Soldier): same `AnthemPt` for `Kobold`, +0/+1,
  plus the matching `AnthemKeyword` with `keyword: Trample` on the same printed line 1.
- **Rageblood Shaman** (`{1}{R}{R}`, 2/3 Minotaur Shaman, printed Trample): line 1 printed
  `Trample`; line 2 `AnthemPt` for `Minotaur`, +1/+1, plus matching `AnthemKeyword` Trample.
- **Sunrise Sovereign** (`{5}{R}`, 5/5 Giant Warrior): line 1 `AnthemPt` for `Giant`, +2/+2, plus
  matching `AnthemKeyword` Trample.

Every definition reuses the reviewed subtype-anthem `AnthemPt` filter from Benalish Marshal /
Merfolk Mistbinder and, where the printed clause grants trample, Captain of the Watch / Goblin
Chieftain's combined `AnthemPt` + `AnthemKeyword` pair. CR 604.2/611.3b (continuous static effect
while the source remains), 613.1f (layer 6 keyword grant), 613.4c (layer 7c P/T modification),
109.5 ("you" resolves to the source's controller) and the printed "other" excluding only the
source; CR 702.9a-b and 702.19a-b for printed Flying/Trample. No new typed contract, primitive or
keyword was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q201_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q201_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q201_canary_lords_simplest_wizened_cenn_pumps_only_another_kithkin`: exact `{W}{W}` cast,
  printed 2/2 body, self-exclusion, +1/+1 to another controlled Kithkin, non-Kithkin and
  opponent's Kithkin unchanged.
- `q201_canary_lords_hardest_rageblood_shaman_grants_trample_and_pumps_minotaurs`: exact
  `{1}{R}{R}` cast, printed 2/3 body and Trample, +1/+1 and trample to another controlled
  Minotaur, non-Minotaur and opponent's Minotaur unchanged without trample.
- `q201_lords_each_card_pumps_only_matching_other_controlled_creatures`: table-driven execution
  of all ten actual cards; exact payment, printed body, self-exclusion, matching controlled buddy
  + printed delta, nonmatching and opposing creatures unchanged, and printed/granted keyword
  boundaries.
- `q201_lords_apply_dynamically_stack_and_stop_when_source_leaves`: all ten cards affect later
  entries dynamically, stop when the source leaves, and two copies stack with each copy pumping
  the other while excluding itself.
- `q201_lords_cast_costs_and_underfunded_rejections`: all ten exact casts and underfunded cast
  rejections with no mana spent, nothing on the stack and the card retained in hand.
- Registry `q201_batch_identity_matches_the_pinned_bulk`,
  `q201_cards_fingerprint_match_pinned_oracle_text`, and
  `q201_subtype_lords_match_printed_shapes` assert exact identities, costs, types, bodies,
  keywords, subtype filters, source exclusion, deltas, optional `AnthemKeyword` grants and the
  presentation line of each static ability.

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
  `b14cb7140de6221256dc209fdb620fe9bd0240ae758ad52a322754f45ab0eeb8`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Non-blocking optional
  improvements (use the `LordCase.subtype` field or drop it; optionally add a wrong-color-only
  rejection case; optionally add multi-subtype negative checks; symbol-name style in two maps)
  were deferred as optional polish after green and no review round was reopened.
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
