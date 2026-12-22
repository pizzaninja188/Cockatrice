# q206-01-staff-magus-cycle (5 cards)

Queue-v206 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face colorless `{3}` Artifacts verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v206/families/q206-01-staff-magus-cycle/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v206/revalidation.tsv` (5 PASS). Pinned ruling counts: 3 per card.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Staff of the Mind Magus | 1466687f-cfe1-4e6e-ad8e-dca5e8e4c06d | Whenever you cast a blue spell or an Island you control enters, you gain 1 life. | `tricerules/tricerules-cards/data/staff_of_the_mind_magus.ron`; `authoring/review-maps/staff_of_the_mind_magus.json` |
| Staff of the Wild Magus | 6bdff38d-0a52-42e5-86ea-edd7029b44f6 | Whenever you cast a green spell or a Forest you control enters, you gain 1 life. | `tricerules/tricerules-cards/data/staff_of_the_wild_magus.ron`; `authoring/review-maps/staff_of_the_wild_magus.json` |
| Staff of the Sun Magus | bd8bc927-e50a-4fab-9803-0602a841c7c2 | Whenever you cast a white spell or a Plains you control enters, you gain 1 life. | `tricerules/tricerules-cards/data/staff_of_the_sun_magus.ron`; `authoring/review-maps/staff_of_the_sun_magus.json` |
| Staff of the Death Magus | c3fda16e-fd56-434e-91ac-561ae0482f43 | Whenever you cast a black spell or a Swamp you control enters, you gain 1 life. | `tricerules/tricerules-cards/data/staff_of_the_death_magus.ron`; `authoring/review-maps/staff_of_the_death_magus.json` |
| Staff of the Flame Magus | fc71710a-8294-4370-89da-7ab1c2b38d19 | Whenever you cast a red spell or a Mountain you control enters, you gain 1 life. | `tricerules/tricerules-cards/data/staff_of_the_flame_magus.ron`; `authoring/review-maps/staff_of_the_flame_magus.json` |

## Typed semantics and shipped analogues

All five share two `Whenever...` triggered abilities both mapping printed Oracle line 1, because
the single printed line has two independent event triggers:

- `WheneverPlayerCastsSpell(caster: Controller, filter: (is_color: Some(<color>)))` →
  `[GainLife(amount: 1, who: Controller)]`. Copied from Wurm's Tooth / Ivory Cup's reviewed color
  cast trigger (with `caster: Controller` for "you cast") and simple life gain.
- `WheneverPermanentEntersBattlefield(controller: Controller, filter: (permanent_type: Some(Land),
  required_subtypes: ["<basic subtype>"]))` → `[GainLife(amount: 1, who: Controller)]`. Copied from
  Geyser Glider / Khalni Heart Expedition's controller landfall trigger with the subtype filter
  matching the 2014-07-18 Staff rulings.

No activation, static ability, target or optional choice. No new typed contract, primitive, keyword
or vocabulary was added. Both abilities use `may: false`, `program: None`, `targeting: None` and
`OracleLines([1])`.

## Rulings disposition (3 per Staff, 15 records)

1. "Each of these artifacts cares about any land with the appropriate basic land type ... not just
   lands named Plains." Exercised for every Staff in
   `q206_staff_magus_cards_land_trigger_scope_and_rulings`: the basic land and a nonbasic land
   with the subtype (`tundra`, `taiga`, `savai_triome`, `badlands`) trigger, while a nonmatching
   basic land and `reliquary_tower` (no basic land type) do not.
2. "Most nonbasic lands don't have basic land types ... Caves of Koilos is neither a Plains nor a
   Swamp." Exercised by the same test for all five Staffs: a nonbasic land with no basic subtype
   (`reliquary_tower`) does not trigger, while a nonbasic land that does have the subtype does.
3. "If you cast a copy of a card ... the ability will trigger. However, if you copy a spell on the
   stack without casting that copy, it will not." Both halves are exercised. The uncast-copy half
   runs for every Staff in `q206_staff_magus_cards_cast_trigger_color_scope_and_uncast_copy` with
   Twincast (blue) or Reverberate (red) copying a matching no-target instant/sorcery: the uncast
   copy creates no second trigger, the whole stack drains, and the Staff gains exactly 1 life for
   the original cast (CR 707.12). The cast-copy half is exercised in
   `q206_staff_magus_wild_magus_triggers_on_cast_prepared_copy` with actual cards Infirmary Healer
   // Stream of Life and Staff of the Wild Magus: casting the green Infirmary Healer gains 1 life,
   and casting its prepared green Stream of Life copy from exile (a real cast event, CR 722.3c) gains
   one more (life 22), with the copy carrying a cast occurrence.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q206_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q206_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q206_canary_staff_simplest_flame_magus_gains_on_red_cast_and_mountain`: flame staff gains 1
  life on a red spell cast and on a Mountain entry; spell resolves afterward.
- `q206_canary_staff_hardest_sun_magus_basic_subtype_and_nonbasic_land_rulings`: white spell,
  Plains, nonbasic `savai_triome` (Plains subtype) count; `reliquary_tower` without a basic land
  type does not.
- `q206_staff_magus_cards_cast_trigger_color_scope_and_uncast_copy`: each Staff's matching cast
  gains exactly 1 life; wrong color gains none; an opponent's matching cast gains none; a
  Twincast/Reverberate uncast copy creates no second trigger while the original cast gains exactly 1;
  the full stack drains after resolution choices are answered so an erroneous second trigger cannot
  be hidden above the original trigger.
- `q206_staff_magus_wild_magus_triggers_on_cast_prepared_copy`: actual Infirmary Healer //
  Stream of Life enters prepared beside Staff of the Wild Magus; casting the green prepared copy
  from exile is a cast event and gains exactly 1 more life (20 -> 21 for the healer, 21 -> 22 for
  the copy), while the copied spell carries a cast occurrence.
- `q206_staff_magus_cards_land_trigger_scope_and_rulings`: each Staff's basic land, nonbasic
  matching-subtype land, nonmatching land, nonbasic no-subtype land, and opponent-controlled
  matching land cases with exact life totals.
- Registry `q206_batch_identity_matches_the_pinned_bulk`,
  `q206_cards_fingerprint_match_pinned_oracle_text` and
  `q206_staff_magus_cards_match_printed_shapes` assert exact identities, costs, colors/color
  identity, two trigger conditions, controller caster/controller land ownership, subtype filters,
  mandatory flat `GainLife(1)` effects and refreshed fingerprints.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All five cards are Commander-legal and fully represented by existing typed primitives. Applicable
CR: 601.2a/603.1/603.2 (cast triggers), 603.6a (entry triggers), 105.2 (spell color), 305.6
(basic land types), 119.3 (life gain) and
707.10/707.12 (copy is not cast). Pinned rulings are dispositioned above; no clause is deferred.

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
  `9122c82a38f4cb11a6cd8af7a05c52d9140c9ad726b7b8001d46f88bb5523b8c`: **changes required** —
  (a) the uncast-copy test loop could break as soon as life reached 21 before an erroneous second
  trigger above the original trigger resolved; fixed by draining the entire stack and answering
  pending choices, then asserting final life 21 and empty stack/pending triggers; (b) the
  cast-copy ruling branch claimed no shipped card casts a copy; corrected by adding the actual-card
  prepared-copy test with Infirmary Healer // Stream of Life and Staff of the Wild Magus and
  updating the family record/map. No RON semantics, map identity or registry shape changed.
- Round 2 delta review frozen bundle SHA-256
  `95739a1952b9d89d80be4ad4c59e63b1d266d697ed5503ba19ba31b2dea1b24a`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence; both round-1 findings closed. Accepted
  non-blocking nit without another review: `build/campaign/queue-v206/evidence/map-evidence-check.log`
  predates the Wild Magus prepared-copy map fixture, but the fresh preparation map batch
  (`build/verification-logs/card-evidence-ed747db3-2aec-4a02-835c-895686646237/20261221-172010-481-Review-map-batch.log`,
  part of `prepare.log`) covers all 13 updated maps and executable references. Pending full
  Rust/CardData final gate is a delivery requirement, not a semantic defect.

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
