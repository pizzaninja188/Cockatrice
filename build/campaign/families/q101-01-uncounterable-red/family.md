# queue-v101 family 01 — uncounterable red

Five cards whose shared typed entry is the reviewed `StaticAbilityDef::SpellCannotBeCountered`
static, each with one independent typed payload. Four are instants; the fifth is a creature that
prints the same static plus two further entries.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-uncounterable-red |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v101/` |
| Status | **verified and ready to push** |
| Batch gate | **`verify-7eb10110-31fe-4438-977a-aa648d6cbf27` PASS (exit 0)** on the r3 reviewed bytes |

## Cards

| Card | Oracle ID | Cost | Type | Payload |
|---|---|---|---|---|
| Heated Debate | `06c3e85c-17d8-44e1-a0f8-07ef3f1624cb` | `{2}{R}` | Instant | 4 to creature or planeswalker |
| Inescapable Blaze | `5fcc057e-e6c2-4e37-a786-9a5ef94926e1` | `{4}{R}{R}` | Instant | 6 to any target |
| Tears of Valakut | `fce335fb-bc67-4fa4-8d38-097f2a661332` | `{1}{R}` | Instant | 5 to creature with flying |
| Volcanic Fallout | `bd6ce147-c991-40ac-b276-65b630fad8b6` | `{1}{R}{R}` | Instant | 2 to each creature and each player |
| Lightning Mare | `7c7948c6-5144-4df0-8e33-117710ae00af` | `{R}{R}` | Creature 3/1 | static + colour block restriction + `{1}{R}` pump |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v101/families/01-uncounterable-red/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 1 / 0 / 0 / 1 / 0.

- **Heated Debate 2021-04-16:** *"If Heated Debate's target is illegal (perhaps because it gained
  protection from red in response) when it tries to resolve, it will be removed from the stack and
  no damage will be dealt."* — **EXERCISED** by
  `q101_uncounterable_red_stale_target_still_costs_the_printed_mana`, which removes the only target
  before resolution, asserts no damage, and asserts the card still reaches the graveyard. The
  protection-from-red wording itself is not re-created; the representable proxy is "the target
  left".
- **Volcanic Fallout 2009-02-01:** *"Volcanic Fallout can be targeted by spells that try to counter
  it … Those spells will still resolve, but the part of their effect that would counter Volcanic
  Fallout won't do anything. Any other effects those spells have will work as normal."* —
  **EXERCISED** by `q101_uncounterable_red_members_deal_their_printed_damage_through_a_counter` and
  `q101_uncounterable_red_sweep_hits_every_creature_and_both_players`: the Counterspell is cast at
  the Fallout, the counterspell resolves to the graveyard, and the Fallout is still on the stack
  when the counterspell has left it.

## The stable typed shape

`StaticAbilityDef::SpellCannotBeCountered` in `faces/0/static_abilities/0`, the reviewed static from
Void Rend, Long Goodbye, Eject and Inevitable Defeat (queue-v58). CR 113.6g makes it function on the
stack; CR 701.6a is what the scenarios observe.

## Payloads, each against a shipped analogue

| Payload | Typed destination | Shipped analogue |
|---|---|---|
| 4 to creature or planeswalker | `DamageTarget(4, Creature \| Planeswalker)` | Sear, Obliterating Bolt, Broadside Barrage |
| 6 to any target | `DamageTarget(6, AnyTarget)` | Searing Spear, Explosive Impact |
| 5 to creature with flying | `DamageTarget(5, Creature + required Flying)` | Leaf Arrow, Pierce the Sky |
| 2 to each creature and each player | `DamageAll(2, Creature)` + `DamagePlayer(2, EachPlayer)` | Dakmor Plague, Dry Spell, Famine |
| colour-declared block restriction | `SelfCombatRestriction(cant_be_blocked_by: is_color Blue)` | Mudbrawler Raiders, Barrenton Cragtreads |
| `{1}{R}` self pump | `AbilityCost::Mana` + `PumpTarget(1, 0, Source)` | Bellows Lizard, Firescreamer (the +1/+0); Nightwing Shade for the cost shape |

## Canaries

- **Simplest: Heated Debate.** One target, one amount, plus the shared static. The planeswalker leg
  is what distinguishes the printed disjunction from a plain creature bolt.
- **Hardest: Lightning Mare.** Three independent entries, and it is the only creature in a family
  of spells, so a face-shape assumption that every member is an instant would fail here.

## Intended red, then green

All seven family-01 scenarios were run with the five RON files removed: every test failed with
`MissingCard(<id>)`, which is the exact "card not admitted" failure. Green followed immediately on
restore.

Five mutations were then applied one at a time and each was observed failing for the intended reason:

| Mutation | Observed red |
|---|---|
| Heated Debate: delete the uncounterable static | `heated_debate: an uncounterable spell is still on the stack after the counterspell resolved (CR 113.6g/701.6a)` |
| Lightning Mare: `is_color: Blue → Red` | `a blue blocker is forbidden against Lightning Mare` |
| Tears of Valakut: delete the `required_keywords: [Flying]` filter | `Tears of Valakut requires a flying target` |
| Volcanic Fallout: delete `DamagePlayer(2, EachPlayer)` | `each player loses two` |
| Heated Debate: collapse the disjunction to `Creature` only | `cast heated_debate: Illegal("target must be a creature on the battlefield")` |

**The counter-resistance assertion had to be rewritten during this work.** Its first form asserted
that the spell and the counterspell both ended in the graveyard — which is also true of a spell that
*was* countered, so the mutation above did not fail it. The final form takes its observation
*between* the two resolutions: after the counterspell has left the stack the spell must still be a
stack object. That form does fail under the mutation, which is the proof it is load-bearing.

## Tests

- `tricerules-core/tests/scenario/q101_batch_a.rs` — 7 actual-card scenarios.
- `tricerules-cards/tests/q101_batch_a.rs` — 3 registry tests.

Scenario coverage: the canary's counter-then-planeswalker-damage path, Lightning Mare's three
entries (both statics, the activated pump, and both the rejection and the acceptance of a blocker by
colour), every spell member's printed damage through a counter attempt, the any-target-versus-
creature-or-planeswalker distinction, the flying rejection, the stale-target fizzle that still pays
its cost, and the full sweep that hits both creatures and both players.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- line 1 → `/faces/0/static_abilities/0` (the uncounterable static),
- line 2 → the payload (`/faces/0/spell_effect/0`, or both `spell_effect` entries for Volcanic
  Fallout),
- Lightning Mare line 2 → `/faces/0/static_abilities/1`, line 3 → `/faces/0/activated_abilities/0`.

## Evidence and limitations

- Fingerprints: five rows added to `presentation/oracle_fingerprints.tsv` from the pinned bulk's
  normalized Oracle text.
- `scripts/check-card-evidence.ps1` PASS with the family's five maps executable.
- `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all -- --check` clean
  (`build/verification-logs/20261204-q101-delta-focused.log`, 29 scenario + 9 registry passing).
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no replacement effect, no mana provenance.
- The planeswalker leg sets the walker's loyalty explicitly before the cast: a directly injected
  walker with no loyalty counters is removed by CR 704.5i before the assertion, which would make the
  leg vacuous. It is set to five, not the printed three, so that the printed four is distinguishable
  from both three and five; a second engine at four loyalty covers the lethal case. This is the
  defence against the vacuous-test defect the campaign has recorded five runs running.
