# queue-v100 family 03 — Destroy target creature or planeswalker

Three black sorceries whose shared typed entry is `Destroy(Chosen(Creature | Planeswalker))`, each
with exactly one announced additional cost.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-destroy-creature-or-planeswalker |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v100/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), committed |

## Cards

| Card | Oracle ID | Cost | Announced additional cost (printed order) |
|---|---|---|---|
| Powerstone Fracture | `f13baf38-27fc-4c5d-8fee-459eefdb32da` | `{1}{B}` | sacrifice an artifact or creature |
| Annihilating Glare | `a75087aa-41bd-4e0f-a118-61b5209356f5` | `{B}` | pay `{4}`, **or** sacrifice an artifact or creature |
| Spark Harvest | `25756e33-25e5-4976-8cce-a39fa2c4b007` | `{B}` | sacrifice a creature, **or** pay `{3}{B}` |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v100/families/03-destroy-creature-or-planeswalker/source/`, joined by Oracle
ID, and the pinned rulings under `.../rulings/`. Ruling counts: 0 / 0 / 1.

Spark Harvest's single pinned 2020-11-10 ruling is dispositioned in its RON header and exercised by
`q100_destroy_planeswalker_hardest_spark_harvest_requires_one_announced_cost`: exactly one
alternative, never none, never twice, and the mana alternative costs exactly `{B}` plus `{3}{B}`.

## The stable typed shape

`Destroy(Chosen(Creature | Planeswalker))` — Dreadbore's and Deadly Derision's payload. The engine
normalizes the two homogeneous `any_of` leaves into one multi-type filter, so the registry test
accepts either the authored disjunction or that normalized form and requires that exactly a creature
and a planeswalker are named.

The family parameter is the **announced cost shape**, which is why this is one family and not a
fragment: all three print one announced additional cost, and the members differ only in whether
that cost is a single sacrifice, a mana-then-sacrifice pair, or a sacrifice-then-mana pair. Both
orders are represented, which is precisely the thing a normalized-text grouping would collapse.

## Announced costs, each against a shipped analogue

| Shape | Typed destination | Shipped analogue |
|---|---|---|
| single filtered sacrifice | `cast_cost_groups` with one `SacrificePermanent` option | Fanatical Offering, Costly Plunder, Deadly Dispute |
| mana then disjunctive sacrifice | `cast_cost_groups` with `Mana` then `SacrificePermanent(any_of)` | Bitter Triumph and Final Payment print the two-option group shape (`DiscardCard` + `PayLife`) |
| sacrifice then mana | the mirror order of the same vocabulary | as above |

None of the three uses `additional_costs`, because the printed sentence announces a cost that the
player chooses ("pay {4} **or** sacrifice", "sacrifice **or** pay"). The single-option groups match
the Fanatical Offering precedent, which also authors a mandatory single-option announced group.

## Canaries

- **Simplest: Powerstone Fracture.** One announced option, one payload, no order question.
- **Hardest: Spark Harvest.** Two alternatives in the harder order, the only pinned ruling, and the
  only member whose mana alternative is a coloured-plus-generic surcharge.

Both were proven red before green:

| Mutation | Observed red |
|---|---|
| Spark Harvest announced `cost: "{3}{B}" → "{2}{B}"` | `q100_destroy_planeswalker_hardest_spark_harvest_requires_one_announced_cost` observed a leftover `{1}` in the pool (`(black, colorless) = (0, 1)` where zero was expected), so the pool assertion pins the surcharge exactly |
| Powerstone Fracture payload `[Creature, Planeswalker] → Creature` | `q100_destroy_planeswalker_each_member_destroys_a_creature_or_planeswalker` failed with "target must be a creature on the battlefield", so the planeswalker leg is load-bearing |

## Tests

`tricerules-core/tests/scenario/q100_batch_c.rs` — 6 actual-card scenarios.
`tricerules-cards/tests/q100_batch_c.rs` — 2 registry tests.

Scenario coverage: the canary's cost-then-payload order, every member destroying both a creature and
a planeswalker (the walker is given printed loyalty 3, that counter value is asserted, and the
walker is asserted present **before** the cast, so CR 704.5i cannot bin it in place of the spell), the artifact leg of the disjunctive
sacrifice, both Annihilating Glare options with the pool debited exactly, Spark Harvest's
zero-and-two announced-cost rejections plus its exact mana leg, and stale-target cost retention.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- line 1 (the announced cost) to `/faces/0/cast_cost_groups/0`,
- line 2 (the destroy) to `/faces/0/spell_effect/0`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v100 batch** on the final bytes:

- Gate `verify-67ad8cf3-4d39-444a-aeca-78286cb0ca17`, **Status Pass, ExitCode 0**.
- Batch `queue-v100` consolidated: this family plus the other two queue-v100 families, 11 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,252 tests passed, 0 failed**, including all 28 `q100_*` tests by name.
- `scripts/check-card-evidence.ps1` also passed: 3679 direct-RON review maps and their executable
  test references.
- Review: round 1 returned changes required for all three families; round 2 (delta) returned
  **approved for reviewed semantics** for all three. Round 2's nits were evidence and wording only,
  so no third round was opened.

## Evidence and limitations

- Fingerprints come from the refresh at `card-data-b3ea4d41-7c06-4975-be77-8873089d1eab`.
- Focused logs retained under `build/verification-logs/campaign-q100-focused/`:
  `q100-scenario.log` (22 scenario tests, EXIT=0), `q100-registry.log` (6 registry tests, EXIT=0),
  `q100-clippy.log` (`cargo clippy --all-targets -- -D warnings`, EXIT=0) and
  `q100-card-evidence.log` (`check-card-evidence.ps1`, PASS 3679 direct-RON maps, EXIT=0).
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no replacement effect, no mana-provenance or
  combat-role concern.
- **Known normalization:** the engine rewrites `Destroy(Chosen(any_of: [Creature, Planeswalker]))`
  into `Destroy(Chosen(kind: AnyPermanent, permanent_types: [Creature, Planeswalker]))`. The registry
  test documents this and accepts both shapes, so a reviewer should read that assertion rather than
  expect the authored disjunction in the loaded registry.
