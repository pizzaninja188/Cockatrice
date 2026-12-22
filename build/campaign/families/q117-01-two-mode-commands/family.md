# queue-v117 family 01 — two-mode commands

Five modal spells whose shared typed entry is `modal_spell` with exactly two one-line modes, each
one shipped effect.

## Delivery summary

| Item | Value |
|---|---|
| Family | q117-01-two-mode-commands |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v117/` |
| Batch | queue-v117, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-ac3ab01f-d341-4bc9-ae0d-b80c3381bacd` exit 0; 12,902 tests passed, 0 failed |
| Status | **verified** — three review rounds approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Modes |
|---|---|---|---|---|
| Command Decision | `1c4afb0d-6d6e-4d21-9fe0-5621cd2fd27c` | `{1}{W}` | Sorcery | destroy target creature with power 4 or greater; draw a card |
| Healing Leaves | `9c675e7a-1d68-44b2-9c1a-543b73782437` | `{G}` | Instant | target player gains 3 life; prevent the next 3 damage to any target |
| Professor's Warning | `e3c8e552-d315-486d-a176-813b3a300174` | `{B}` | Instant | put a +1/+1 counter on target creature; target creature gains indestructible |
| Rip Apart | `cbdbf18f-0180-4ade-a79e-1e644dd42d6f` | `{R}{W}` | Sorcery | 3 damage to target creature or planeswalker; destroy target artifact or enchantment |
| Thunderbolt | `6ffae2fa-511a-45bf-93c4-5d53c85324f5` | `{1}{R}` | Instant | 3 damage to target player or planeswalker; 4 damage to target creature with flying |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v117/families/01-two-mode-commands/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 0 / 0 /
0**. There is no card-specific ruling to disposition.

## The stable typed shape

`CardFace::modal_spell` with `min_modes: 1`, `max_modes: 1`, exactly two modes, and exactly one
printed effect per mode. Every effect leaf is shipped: `Destroy` with a power filter (Moment of
Valor), `Draw` (Cryptic Command), `TargetPlayerGainsLife` and `PreventNextDamage` (Healing Salve),
`PutCounters(PlusOnePlusOne)` and `GrantKeywords([Indestructible])` (Light of Hope, Valorous
Stance), `DamageTarget` with a creature-or-planeswalker union (Ready to Rumble), `Destroy` with an
artifact-or-enchantment union (Hivespine Wolverine) and `DamageTarget` with a player-or-planeswalker
union and a flying filter (Flame Jet, Glorious Decay). Each mode keeps its printed targeting shape; Healing Leaves uses inline targets and authors no explicit group.

## Copy from / differences / distinguishing tests

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Command Decision | Moment of Valor + Cryptic Command | white sorcery; power-4 destroy and untargeted draw | `q117_modal_command_decision_destroys_only_power_four_or_greater`, `q117_modal_command_decision_draw_mode_draws_exactly_one` |
| Healing Leaves | Healing Salve | green functional reprint | `q117_modal_canary_simplest_healing_leaves_life_mode_targets_a_player`, `q117_modal_healing_leaves_prevention_mode_absorbs_three_damage` (prevents exactly 3 of 5) |
| Professor's Warning | Light of Hope + Valorous Stance | black one-mana instant; counter and indestructible only | `q117_modal_professors_warning_counter_mode_places_one_counter`, `q117_modal_professors_warning_indestructible_mode_survives_destruction` |
| Rip Apart | Ready to Rumble + Hivespine Wolverine | two-color sorcery; damage and artifact/enchantment destroy | `q117_modal_rip_apart_damage_mode_hits_a_creature_and_destroy_mode_hits_an_enchantment` |
| Thunderbolt | Flame Jet + Glorious Decay | red instant; player/planeswalker and flying-creature modes | `q117_modal_canary_hardest_thunderbolt_damages_a_player_or_planeswalker_target`, `q117_modal_thunderbolt_flying_mode_requires_a_flying_creature` |

Reused evidence: the analogue cards own every typed effect and target filter. This family adds the
actual identities, costs, mode order and printed presentation mapping. No new primitive,
composition, engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Healing Leaves** — one mana, a functional reprint of Healing Salve; both modes are
  already shipped together.
- Hardest: **Thunderbolt** — two different target unions (player-or-planeswalker, flying creature)
  and a required-keyword filter.

## Tests

`tricerules-core/tests/scenario/q117_batch_a.rs` — thirteen family-01 scenarios: Healing Leaves
canary and exact prevention, Thunderbolt canary, non-flying rejection and planeswalker damage,
Command Decision destroy/draw, power-3 rejection and stale sole target, Professor's Warning counter
and indestructible, Rip Apart both modes and planeswalker damage, out-of-class target rejection,
and the planeswalker branch of the creature-or-planeswalker union.

`tricerules-cards/tests/q117_batch_a.rs` — `q117_modal_commands_map_two_one_line_modes`,
`q117_modal_commands_pin_the_printed_payload_parameters`, the batch identity test and the
fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Command Decision | 3 | `/faces/0/modal_spell`; `modes/0`; `modes/1` |
| Healing Leaves | 3 | `/faces/0/modal_spell`; `modes/0`; `modes/1` |
| Professor's Warning | 3 | `/faces/0/modal_spell`; `modes/0`; `modes/1` |
| Rip Apart | 3 | `/faces/0/modal_spell`; `modes/0`; `modes/1` |
| Thunderbolt | 3 | `/faces/0/modal_spell`; `modes/0`; `modes/1` |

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

Commander-legal. CR 700.2 (mode chosen as cast), 601.2b/601.2c (mode and target announcement),
115.1 (target groups), 115.4 (any target), 306.1/120.3c (planeswalker targets), 120.3 (damage), 121.1 (draw), 122.1
(counters), 208.1 (power), 608.2b (stale target) and 702.9a-b (flying) are cited in the RON comments
and exercised by the named scenarios. No client, networking, privacy or physical-identity surface
changed, so manual/GUI acceptance is **N/A**.
