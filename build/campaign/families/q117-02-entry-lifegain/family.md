# queue-v117 family 02 — entry lifegain

Four creatures whose shared typed entry is a creature-entry trigger gaining exactly 1 life, with
independently printed controller/source scopes and shipped riders.

## Delivery summary

| Item | Value |
|---|---|
| Family | q117-02-entry-lifegain |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v117/` |
| Batch | queue-v117, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-ac3ab01f-d341-4bc9-ae0d-b80c3381bacd` exit 0; 12,902 tests passed, 0 failed |
| Status | **verified** — three review rounds approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider / scope |
|---|---|---|---|---|---|
| Essence Warden | `6ca2a89e-7032-4864-b4e9-66f3178f90ab` | `{G}` | Creature — Elf Shaman | 1/1 | any player's other creature enters |
| Greenhouse Propagator | `b6b77cb9-49a5-4d1a-ae2d-02ae176dc1fa` | `{2}{G}` | Creature — Cat Druid | 2/3 | your other creatures; `{T}: Add {G}` |
| Kor Celebrant | `3f8f0ce9-d2ce-45cc-9fbf-0e2819b07a3e` | `{2}{W}` | Creature — Kor Cleric | 1/4 | this creature or another creature you control |
| Prosperous Innkeeper | `da785227-cf8a-4d44-9e7c-fc909ea868f2` | `{1}{G}` | Creature — Halfling Citizen | 1/1 | entry Treasure; your other creatures |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v117/families/02-entry-lifegain/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 0 / 0 / 0**.

| Ruling | Disposition |
|---|---|
| Essence Warden 2025-01-24: if it enters at the same time as one or more other creatures, its ability triggers once for each of those other creatures | **EXERCISED** twice: `q117_lifegain_essence_warden_enters_with_other_creatures_in_one_event` returns the Warden and two other creatures with Ascend from Avernus in one simultaneous event and requires exactly two life (one per other creature, none for itself); `q117_lifegain_canary_simplest_essence_warden_triggers_for_each_simultaneous_other_creature` also proves three simultaneous Saproling tokens create three triggers. |

## The stable typed shape

`TriggerCondition::WheneverPermanentEntersBattlefield` with `filter.permanent_type: Creature` and a
shared `GainLife(amount: 1)` effect. The family deliberately keeps the printed scope distinct:
`controller: AnyPlayer` + `exclude_source: true` for Essence Warden, `controller: Controller` +
`exclude_source: true` for Greenhouse Propagator and Prosperous Innkeeper, and `controller:
Controller` without source exclusion for Kor Celebrant. Shipped leaves: Soul Warden, Impassioned
Orator, Bogwater Lumaret, Llanowar Elves and Brazen Freebooter.

## Copy from / differences / distinguishing tests

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Essence Warden | Soul Warden | exact trigger copy; Elf Shaman 1/1 | `q117_lifegain_canary_simplest_essence_warden_triggers_for_each_simultaneous_other_creature`, `q117_lifegain_essence_warden_own_entry_does_not_trigger`, `q117_lifegain_essence_warden_counts_opposing_creatures_too` |
| Greenhouse Propagator | Impassioned Orator + Llanowar Elves | adds the printed tap-for-green mana ability | `q117_lifegain_greenhouse_propagator_only_counts_your_creatures_and_taps_for_green` |
| Kor Celebrant | Bogwater Lumaret | source-inclusive trigger; 1/4 | `q117_lifegain_kor_celebrant_counts_itself_and_your_other_creatures` |
| Prosperous Innkeeper | Impassioned Orator + Brazen Freebooter | two separate triggers and the Treasure token | `q117_lifegain_canary_hardest_prosperous_innkeeper_treasure_then_controlled_entry` |

Reused evidence: Soul Warden owns the any-player source-excluding trigger; Impassioned Orator and
Bogwater Lumaret own the two controller-scoped variants; Llanowar Elves owns the mana ability;
Brazen Freebooter owns the Treasure token. This family adds the actual identities, bodies and
printed scopes. No new primitive, composition, engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Essence Warden** — one mana, one line, the pinned simultaneous-entry ruling.
- Hardest: **Prosperous Innkeeper** — two entry triggers, a Treasure token dependency and the
  source exclusion.

## Tests

`tricerules-core/tests/scenario/q117_batch_a.rs` — seven family-02 scenarios: Essence Warden canary,
own-entry exclusion, any-player scope and simultaneous entry with other creatures; Prosperous
Innkeeper canary; Greenhouse Propagator scope and mana ability; Kor Celebrant self-inclusion and
controller scope.

`tricerules-cards/tests/q117_batch_a.rs` — `q117_entry_lifegain_maps_each_printed_trigger`, the batch
identity test and the fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Essence Warden | 1 | `/faces/0/triggered_abilities/0` |
| Greenhouse Propagator | 2 | `/faces/0/triggered_abilities/0`; `/faces/0/activated_abilities/0` |
| Kor Celebrant | 1 | `/faces/0/triggered_abilities/0` |
| Prosperous Innkeeper | 2 | `/faces/0/triggered_abilities/0`; `/faces/0/triggered_abilities/1` |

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

Commander-legal. CR 603.6a (entry triggers), 603.2 (one trigger per entering creature), 119.3 (life
gain), 111.1/111.10a (Treasure token), 605.1a/605.3b (mana ability) and 118.3 (tap cost) are cited
in the RON comments and exercised by the named scenarios. No client, networking, privacy or
physical-identity surface changed, so manual/GUI acceptance is **N/A**.
