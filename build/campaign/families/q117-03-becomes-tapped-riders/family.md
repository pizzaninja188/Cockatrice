# queue-v117 family 03 — becomes-tapped riders

Three creatures whose shared typed entry is `WheneverSelfBecomesTapped` plus exactly one shipped
rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q117-03-becomes-tapped-riders |
| Cards | 3 |
| Band | simple single-trigger cohort (3–10) |
| Queue | `build/campaign/queue-v117/` |
| Batch | queue-v117, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-ac3ab01f-d341-4bc9-ae0d-b80c3381bacd` exit 0; 12,902 tests passed, 0 failed |
| Status | **verified** — three review rounds approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---|---|
| Vampire Envoy | `cfc50aef-b17b-4fc1-af07-fe43b89689b7` | `{2}{B}` | Creature — Vampire Cleric Ally | 1/4 | gain 1 life; Flying |
| Wakandan Tusker | `9e8ffb63-1a7b-4ebe-839d-d5192522db65` | `{1}{G/W}` | Creature — Elephant | 2/3 | gain 1 life and scry 1 |
| Reckless Racer | `d9a09e7f-6bef-4e75-b5c7-cea20a69cf02` | `{2}{R}` | Creature — Human Pilot | 2/3 | optional discard, then draw; First strike |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v117/families/03-becomes-tapped-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 0 / 2**.

| Ruling | Disposition |
|---|---|
| Vampire Envoy 2016-01-22: triggers whenever it becomes tapped for any reason, including attacking, but not when it enters tapped | **EXERCISED** by `q117_tapped_canary_simplest_vampire_envoy_attacks_and_gains_one_life` and `q117_tapped_vampire_envoy_entering_tapped_does_not_trigger` |
| Reckless Racer 2017-02-09: the creature must actually change from untapped to tapped | **EXERCISED** by `q117_tapped_canary_hardest_reckless_racer_optional_discard_draws_one` (Terashi's Cry taps it from untapped) and `q117_tapped_reckless_racer_already_tapped_does_not_trigger_again` (a second tap creates no trigger) |
| Reckless Racer 2017-02-09: triggered ability, not an activated ability | **EXERCISED** by the same scenario's optional discard prompt and by the decline scenario |

## The stable typed shape

`TriggerCondition::WheneverSelfBecomesTapped` on the source, one triggered ability, one shipped
rider and no other rules text except the printed keyword. Vampire Envoy and Reckless Racer add a
face-level keyword; Wakandan Tusker adds a second effect to the same trigger. Shipped leaves:
Chrome Companion and Wanderbrine Preacher (life trigger), Samite Herbalist and Compassionate Healer
(life plus scry), Rescue Leopard (optional discard-then-draw Program).

## Copy from / differences / distinguishing tests

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Vampire Envoy | Chrome Companion / Shuttle Ace | black 1/4 flier; printed Flying | `q117_tapped_canary_simplest_vampire_envoy_attacks_and_gains_one_life`, `q117_tapped_vampire_envoy_entering_tapped_does_not_trigger` |
| Wakandan Tusker | Samite Herbalist | hybrid green/white Elephant 2/3 | `q117_tapped_wakandan_tusker_gains_one_life_and_scries_one` |
| Reckless Racer | Rescue Leopard | red 2/3 with First strike | `q117_tapped_canary_hardest_reckless_racer_optional_discard_draws_one`, `q117_tapped_reckless_racer_can_decline_the_optional_discard` |

Reused evidence: the analogues own the shared trigger and each rider. This family adds the actual
identities, bodies, keywords and source scopes. No new primitive, composition, engine, protobuf,
relay or client change.

## Canaries and ordering

- Simplest: **Vampire Envoy** — one untargeted life trigger after a real attack tap.
- Hardest: **Reckless Racer** — optional discard Program with a draw only on the chosen branch.

## Tests

`tricerules-core/tests/scenario/q117_batch_a.rs` — six family-03 scenarios: Vampire Envoy attack
and entering-tapped, Reckless Racer discard, decline and already-tapped, Wakandan Tusker life plus
scry.

`tricerules-cards/tests/q117_batch_a.rs` —
`q117_becomes_tapped_maps_the_shared_trigger_and_each_rider`, the batch identity test and the
fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Vampire Envoy | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |
| Wakandan Tusker | 1 | `/faces/0/triggered_abilities/0` |
| Reckless Racer | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit reported `problems: 0`.

## Fingerprints

The single queue-v117 refresh added 12 fingerprint rows and 12 checklist flips across the batch, no
unrelated drift. Each family record cites the same refresh log.

## Batch gate

`verify-ac3ab01f-d341-4bc9-ae0d-b80c3381bacd` exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **12,902 tests passed,
0 failed** across 21 test suites, including CardData, the dependency boundary, all five package
format checks, all-target Clippy and the full Rust suite. This is the queue-v117 consolidated gate
covering `01-two-mode-commands..03-becomes-tapped-riders` (12 cards). No engine, protobuf, relay or
client file changed.

## Independent review

Round 1 on bundle `dc9778d1514eda00012fca78b62b4640a1af307c21086d620fc054f87ebcadc8`
and round 2 on bundle `9a87a4f778c5419d953dd5099089435d0d6994d7cf84591ef61cbaa36a42bf60`
found no card-definition semantic errors but did find test-evidence defects. The fixes changed test
expectations (a real fizzle-log assertion, a Professor's Warning subject pin, an Ascend from Avernus
simultaneous-entry scenario, and the CR 701.9 discard citation), so one justified third round was
run on bundle `7d53c3d6450f1bd8000d744017c674c0a0069ee20593454828d35e6d6a1972ff`; all three
families were APPROVED with no blocking defects. Accepted evidence/clerical nits were fixed without
further review: CR 115.4 attribution, the Cryptic Command draw analogue, map symbol labels, family
record wording, scry-count and exact-keyword pins, and the RON comment naming the already-tapped
test.

## MTG applicability

Commander-legal. CR 603.2 (becomes-tapped triggers), 508.1f (attacking taps the creature), 119.3
(life gain), 701.22 (scry), 701.9 (discard), 121.1 (draw) and 702.7a-b (first strike) are cited in
the RON comments and exercised by the named scenarios. No client, networking, privacy or
physical-identity surface changed, so manual/GUI acceptance is **N/A**.
