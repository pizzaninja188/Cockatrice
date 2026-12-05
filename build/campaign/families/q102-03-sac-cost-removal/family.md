# queue-v102 family 03 — sacrifice-cost removal

Three instants whose shared typed entry is one mandatory additional sacrifice of a creature you
control, each with a different shipped removal payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-sac-cost-removal |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v102/` |
| Status | **verified: round-1 fixes applied, round-2 review approved, consolidated batch gate exit 0** |
| Batch gate | **`verify-e026ccf0-3269-4493-a8d9-b662b3cdd392` PASS (exit 0)** on the unchanged reviewed tree, covering 01-devoid-exile, 02-raid-counters and 03-sac-cost-removal (one gate for the batch) |

## Cards

| Card | Oracle ID | Cost | Payload |
|---|---|---|---|
| Fiery Conclusion | `91af3c81-615a-4b89-acf2-34c72001ebbd` | `{1}{R}` | 5 damage to target creature |
| Spontaneous Combustion | `0f81064d-01cd-4a61-8aea-2544e4d14b70` | `{1}{B}{R}` | 3 damage to each creature |
| Launch Party | `f713a6b4-bd9c-4bc3-9e00-26ecf16e4a92` | `{3}{B}` | Destroy target creature; its controller loses 2 life |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v102/families/03-sac-cost-removal/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 2 / 2 / 4.

1. **All three 2013-04-15 comments:** *"You must sacrifice exactly one creature to cast this spell; you
   cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures."*
   — **EXERCISED** by `q102_sac_cost_removal_cards_require_exactly_one_sacrifice`, which rejects a
   zero-sacrifice cast and a two-selection cast on every member.
2. **All three 2013-04-15 comments:** *"Players can only respond once this spell has been cast and all
   its costs have been paid. No one can try to destroy the creature you sacrificed to prevent you from
   casting this spell."* — **EXERCISED** by the Fiery Conclusion and Launch Party canaries, which
   assert the sacrifice is already in the graveyard while the spell is still on the stack.
3. **Launch Party 2012-10-01:** *"If the target creature is an illegal target when Launch Party tries to
   resolve, it won't resolve and none of its effects will happen. No player will lose 2 life."*
   — **EXERCISED** by
   `q102_sac_cost_removal_launch_party_stale_target_costs_stay_paid_and_no_life_is_lost`.
4. **Launch Party 2012-10-01:** *"If you sacrifice an attacking or blocking creature during the declare
   blockers step, it won't deal combat damage …"* — **NOT EXERCISED:** that is the engine's ordinary
   combat-sacrifice timing, not a Launch Party-specific contract. The family asserts the cast-cost
   timing instead.

## The stable typed shape

One `additional_costs: [AdditionalCost::SacrificePermanent { filter: (kind: Creature, controller: You) }]`
— the reviewed shape from Collateral Damage, Village Rites, Altar's Reap and Skulltap. The payload is
a per-card parameter.

## Why the costs must not be merged away

The band warns against merging different activation costs just because normalization collapses their
symbols. Here the point is the opposite: all three print the *identical* sacrifice line, and the
registry test asserts that identity while asserting that the three payloads are genuinely distinct
shapes. A change that fused this family with, say, the cost-only `Demon of Catastrophes` (a creature
with no removal payload) would fail the payload-distribution assertion.

## Why this is not merged with the q99 sacrifice-damage cohort

The q99 cohort required a `DamageTarget(kind: AnyTarget)` payload on every member. This family's
payloads are creature-only damage, a mass sweep, and destroy-plus-drain; none is any-target, so the
cohorts are different typed shapes, not fragments of one another.

## Canaries

- **Simplest: Fiery Conclusion.** The shared cost plus one targeted damage.
- **Hardest: Launch Party.** The shared cost plus destroy and a controller drain, with a pinned
  stale-target ruling on the drain.

## Intended red, then green

The seven family-03 scenarios were green, then these mutations were applied individually, observed
failing for the intended reason, and restored:

| Mutation | Observed red |
|---|---|
| Launch Party: `LoseLife` `Fixed(2) → Fixed(3)` | `the destroyed creature's controller loses the printed two` (left 17, right 18) |
| Fiery Conclusion: `additional_costs` removed | `the spell cannot be cast without sacrificing a creature` |
| Engine probe: disable the CR 608.2b fizzle branch | `Launch Party must fizzle rather than resolve` |

**Review round 1 found the Launch Party stale-target test vacuous for the ruling it cites:** it
removed the target with a bare state splice, which leaves the target receipt current; `Destroy` then
found nothing and the last-known-information drain found no controller, so both assertions passed
without the whole-spell fizzle the pinned 2012-10-01 ruling requires. The fix moves the victim with
the engine helper (bumping the zone-change generation), asserts the engine's own fizzle log, checks
both players' life totals, and adds a live bystander that must not be retargeted. The engine probe
confirms the corrected test now catches a missing fizzle.

## Tests

- `tricerules-core/tests/scenario/q102_batch_c.rs` — 7 actual-card scenarios.
- `tricerules-cards/tests/q102_batch_c.rs` — 2 registry tests.
- Focused run: `cargo test -p tricerules-core --test scenario q102_` (21 tests across the batch) and
  `cargo test -p tricerules-cards --test mechanic_registry q102_` (6 tests), both green after the
  round-1 fixes, and all 27 re-run green inside the batch gate log (`verify-e026ccf0-3269-4493-a8d9-b662b3cdd392`).
- Family tests: 7 scenario + 2 registry.

Scenario coverage: the Fiery Conclusion canary (sacrifice paid before resolution, exactly five damage,
mana value unchanged, pool empty), the Launch Party canary (destroy plus controller drain, caster life
untouched), every member's printed payload including the untargeted both-sides sweep, the
exactly-one-sacrifice rejection, the land-as-sacrifice rejection, the opponent's-creature rejection
(CR 701.21a), and the Launch Party stale-target no-drain path.

## Presentation

- Fiery Conclusion line 1 → `/faces/0/additional_costs/0`, line 2 → `/faces/0/spell_effect/0`;
- Spontaneous Combustion line 1 → `/faces/0/additional_costs/0`, line 2 → `/faces/0/spell_effect/0`;
- Launch Party line 1 → `/faces/0/additional_costs/0`, line 2 → `/faces/0/spell_effect/0`,
  `/faces/0/spell_effect/1` and `/faces/0/targeting`.

## Evidence and limitations

- Fingerprints: three rows added to `presentation/oracle_fingerprints.tsv`; the diff was reviewed and
  contains no unrelated drift.
- `scripts/check-card-evidence.ps1` PASS with the family's three maps executable.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no mana provenance.
- **NOT EXERCISED:** the combat-sacrifice timing ruling in item 4 above.
- Round 1 fixed two evidence weaknesses: the stale-target test was vacuous for its cited ruling, and
  the "both players' pools" message described a helper that only reads player 0.
