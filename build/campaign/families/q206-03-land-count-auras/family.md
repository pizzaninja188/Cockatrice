# q206-03-land-count-auras (3 cards)

Queue-v206 family 3 (simple single-primitive cohort, 3 cards). All three are Commander-legal
normal single-face Aura Enchantments verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v206/families/q206-03-land-count-auras/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v206/revalidation.tsv` (3 PASS). Pinned ruling counts: Blanchwood Armor 0;
Granite Grip 0; Quag Sickness 3.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blanchwood Armor | 80ea56ad-e741-4a85-b4e8-ce62e7d593d5 | Enchant creature / Enchanted creature gets +1/+1 for each Forest you control. | `tricerules/tricerules-cards/data/blanchwood_armor.ron`; `authoring/review-maps/blanchwood_armor.json` |
| Granite Grip | 19e09405-3294-4f98-a18f-60cf0a8a2e4e | Enchant creature / Enchanted creature gets +1/+0 for each Mountain you control. | `tricerules/tricerules-cards/data/granite_grip.ron`; `authoring/review-maps/granite_grip.json` |
| Quag Sickness | c7f2c629-0d3a-4556-951e-6bc5d74fd7bc | Enchant creature / Enchanted creature gets -1/-1 for each Swamp you control. | `tricerules/tricerules-cards/data/quag_sickness.ron`; `authoring/review-maps/quag_sickness.json` |

## Typed semantics and shipped analogues

All three are `Enchantment — Aura` with `spell_effect: [AuraAttach()]` (`target` default:
creature) and one `AttachedModifier` static ability on Oracle line 2:

- `count: Some(Cohort { cohort: Battlefield(filter: (controllers: Controller,
  matching: (kind: AnyPermanent, required_subtypes: ["<Forest|Mountain|Swamp>"]))),
  aggregate: Count })`
- `power_per_match` / `toughness_per_match`: Blanchwood `+1/+1`, Granite `+1/+0` (omitted
  toughness match default 0), Quag `-1/-1`.

The count is evaluated live relative to the Aura controller (not the enchanted creature's
controller), matching the pinned Quag Sickness rulings. Copied from Green/Red Ward and Glaring
Aegis's `AuraAttach` + `AttachedModifier` Aura body, Luxior / Song of Stupefaction's
`AttachedModifier.count` shape, and Gold Rush's `BattlefieldPermanents` controlled-land count.
No new typed contract, primitive, keyword or vocabulary was added. No triggers, activations or
targeting beyond the Aura's creature target.

## Rulings disposition

- **Quag Sickness (2010-08-15, 3 records):**
  1. "The ability cares about lands with the land type Swamp, not necessarily lands named Swamp."
     Exercised with `badlands` (nonbasic Land — Swamp Mountain) in both the hardest canary and the
     full cohort scenario; basic `swamp` also counts.
  2. "This ability counts the number of Swamps controlled by Quag Sickness's controller, not the
     enchanted creature's controller." Exercised by casting on an opponent's creature while the
     opponent controls a Swamp/lands: opponent lands do not count; P0's Swamps do. The full
     cohort test applies the same Aura-controller scope to all three Auras.
  3. "This bonus is not fixed; it changes as the number of Swamps you control changes." Exercised
     by entering new matching lands and moving matching lands to the graveyard after the Aura is
     attached, asserting the exact live P/T each time.
- **Blanchwood Armor / Granite Grip:** no pinned rulings. Their basic-subtype, controller-scope
  and live-count behavior is covered by the same shared scenario (including a nonbasic `taiga`
  with Forest and Mountain subtypes, and `reliquary_tower` as a land without a basic subtype).

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q206_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q206_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q206_canary_aura_simplest_blanchwood_armor_counts_live_forests`: attaches, 0/1/2 Forests and
  nonmatching Island, then nonbasic Forest `taiga`, asserting live P/T for each count.
- `q206_canary_aura_hardest_quag_sickness_counts_aura_controller_swamps_live`: enchanted P1
  creature with P1 Swamp not counting; nonbasic `badlands` and basic Swamp update -1/-1 live.
- `q206_land_count_auras_scale_live_with_aura_controller_basic_subtype_lands`: for all three
  cards, opponent matching lands do not count, controlled matching basic and nonbasic lands do,
  nonmatching/no-subtype lands do not, removing matching lands updates the bonus back to zero,
  and the Aura goes to the graveyard when its creature leaves.
- `q206_land_count_auras_fizzle_stale_targets_and_reject_noncreatures`: for all three, a creature
  target removed before Aura resolution fizzles the Aura spell to the graveyard with cast mana
  spent, and targeting a land is rejected atomically with no mana spent.
- Registry `q206_batch_identity_matches_the_pinned_bulk`,
  `q206_cards_fingerprint_match_pinned_oracle_text` and
  `q206_land_count_auras_match_printed_shapes` assert identity, cost, colors/color identity,
  `AuraAttach` creature target, one `AttachedModifier`, exact per-match power/toughness deltas,
  live `Battlefield` `Count` over `Controller` permanents with the printed basic land subtype,
  no extra keywords/protections/restrictions/abilities and refreshed fingerprints.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All three cards are Commander-legal and fully represented by existing typed primitives. Applicable
CR: 303.4 (Aura), 115.1/608.2b (Aura target and stale fizzle), 305.6 (basic land types), 613.4c
(attached layer-7c P/T modifier with count), 608.2h (live count) and 704.5m (Aura leaves with
illegal/absent recipient). All pinned Quag Sickness rulings are dispositioned above; no printed
clause is deferred.

## Evidence

- Red canaries `build/campaign/queue-v206/evidence/red-canaries.log` (exit 101; all six canaries
  failed before RON admission).
- Green canaries `build/campaign/queue-v206/evidence/green-canaries.log` (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v206/evidence/scenario-tests.log` (exit 0, 14/14) and
  focused registry `build/campaign/queue-v206/evidence/registry-tests.log` (exit 0, 5/5).
- Map evidence `build/campaign/queue-v206/evidence/map-evidence-check.log` (exit 0, 13 maps and
  executable test references).
- Preparation `build/campaign/queue-v206/evidence/prepare.log` (exit 0: formatting, canonical IDs,
  conformance, all 19 exact focused tests, authoring Clippy lint, 13 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation; logs under
  `build/verification-logs/prepare-card-batch-04902ddd-7844-4310-a450-3996c42ab4ea/`).
- Metadata Refresh added 13 fingerprint rows and 13 checklist flips (7373 -> 7386), no unrelated
  drift (`build/campaign/queue-v206/evidence/refresh-metadata.log`).

## Review

- Round 1 frozen bundle SHA-256
  `06cce61aa3ee7d071c5edcff93653a46506b31353fb16cbccb93dca4402eae0f`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking nit deferred:
  CR 608.2h citation for the live static count should be 611.3a/604.1 (alongside 613.4c); behavior
  and evidence are correct. Pending full Rust/CardData final gate is a delivery requirement, not
  a semantic defect.

## Batch gate and delivery

Full batch gate on committed final tree `4cb0f9dcb1b272529a674a9c43c08e446063b899` (product commit)
via `build/campaign/run-final-gate.sh`: passing gate
`verify-682c68b0-a9eb-4e0a-aeca-0160d68e0968` PASS exit 0
(`build/campaign/queue-v206/evidence/20261221-172917-q206-gate-batch-v206.log`, summary
`build/verification-logs/verify-682c68b0-a9eb-4e0a-aeca-0160d68e0968/summary.json`): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy and
the full Rust suite passed: **14,892 passed / 0 failed / 1 ignored across 21 suites**. The full
combined batch gate covers all three queue-v206 families:
`q206-01-staff-magus-cycle`, `q206-02-talisman-cycle` and
`q206-03-land-count-auras` (13 cards). The product commit was pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`4cb0f9dcb1b272529a674a9c43c08e446063b899`. Manual/GUI acceptance: **N/A**.
