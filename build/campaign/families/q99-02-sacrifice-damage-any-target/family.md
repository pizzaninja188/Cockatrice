# queue-v99 family 02 — Sacrifice a permanent, deal N damage to any target

Five red spells whose shared typed shape is one **mandatory** additional sacrifice cost at cast plus
one any-target damage payload. The family parameters are the printed amount and the sacrificed
permanent's filter.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-sacrifice-damage-any-target |
| Cards | 5 |
| Band | multi-clause composition 3–5 |
| Queue | `build/campaign/queue-v99/` |
| Status | **delivered** — reviewed, batch gate Pass (exit 0), pushed |

## Cards

| Card | Oracle ID | Cost | Type | Sacrifice filter | Damage |
|---|---|---|---|---:|---:|
| Collateral Damage | `b89dd47e-0f65-41f0-ad23-cefc61e68978` | `{R}` | Instant | creature you control | 3 |
| Reckless Abandon | `f24d5187-0f80-4528-bf44-03ae146f3551` | `{R}` | Sorcery | creature you control | 4 |
| Shrapnel Blast | `d3c623f3-c7c9-47c0-8096-6dee3267baff` | `{1}{R}` | Instant | artifact you control | 5 |
| Improvised Club | `20c705e3-4141-41f8-ad73-bf953f0e1ddd` | `{1}{R}` | Instant | artifact **or** creature you control | 4 |
| Artillerize | `d14a8d90-13c0-4eb0-ab7b-86edb2c7fb96` | `{3}{R}` | Instant | artifact **or** creature you control | 5 |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v99/families/02-sacrifice-damage-any-target/source/`
and the pinned rulings under `.../rulings/`. Ruling counts: 3 / 2 / 2 / 0 / 1.

| Card | Ruling | Status |
|---|---|---|
| Collateral Damage | respond only after costs are paid | EXERCISED — the canary asserts the creature is already in the graveyard while the spell is on the stack |
| Collateral Damage | sacrifice during declare blockers ⇒ no combat damage | NOT EXERCISED — that is the engine's ordinary sacrifice path, not this card's text |
| Collateral Damage | exactly one creature, never zero, never two | EXERCISED — `q99_sacrifice_damage_cards_require_exactly_one_sacrifice` |
| Reckless Abandon | respond only after costs are paid | EXERCISED — the cost entry is the identical `additional_costs` shape as Collateral Damage, whose canary asserts the fodder is already in the graveyard while the spell is on the stack |
| Reckless Abandon | exactly one creature | EXERCISED — `q99_sacrifice_damage_cards_require_exactly_one_sacrifice` rejects zero and two selections |
| Shrapnel Blast | respond only after costs are paid | EXERCISED — `q99_sacrifice_damage_shrapnel_blast_sacrifices_an_artifact_not_a_creature` |
| Shrapnel Blast | exactly one artifact | EXERCISED — the same scenario rejects a creature-only board |
| Artillerize | the artifact or creature is sacrificed as costs are paid | EXERCISED — `q99_sacrifice_damage_canary_hardest_artillerize_disjunction_and_printed_five` |

## The stable typed shape

```
additional_costs: [SacrificePermanent(filter: ...)]
spell_effect:     [DamageTarget(amount: N, target: (kind: AnyTarget))]
```

The sacrifice is `additional_costs`, **not** a `cast_cost_groups` option. It needs no announcement: `cast_cost_groups` records an announced cost choice (CR 601.2b), while
`additional_costs` requires no announcement at all. Some shipped cards do author the identical
"artifact or creature" wording through a mandatory single-option `cast_cost_groups` entry (Fanatical
Offering, Costly Plunder, Deadly Dispute), so the distinction is whether the cost needs an announced
receipt, not whether it is optional.
`registry.rs::validate` enforces that an additional selected-permanent cost filter is
`Creature | AnyPermanent`, `controller: You`, and walks an `any_of` disjunction branch by branch via
`all_terminal_filters_match`, which is exactly what all three filter variants here satisfy.

The damage payload is Shock's and Agonizing Syphon's `DamageTarget(AnyTarget)` shape at the printed
amount.

## Riders, each against a shipped analogue

| Filter | Typed destination | Shipped analogue |
|---|---|---|
| creature you control | `SacrificePermanent(kind: Creature, controller: You)` | Village Rites, Altar's Reap, Bone Splinters |
| artifact you control | `SacrificePermanent(kind: AnyPermanent, permanent_types: [Artifact])` | Trash for Treasure |
| artifact or creature | the same with `any_of: Some([...])` | Bartolomé del Presidio, Acolyte of Aclazotz |

## Canaries

- **Simplest: Collateral Damage.** `{R}`, one creature filter, the smallest amount. It is the canary
  for "cost already paid when the spell is on the stack".
- **Hardest: Artillerize.** `{3}{R}`, the disjunctive filter, the largest amount, and the one pinned
  ruling. Both filter branches are exercised, because a disjunction that silently collapses to one
  branch would still pass a single-leg test.

Red before green:

| Mutation | Observed red |
|---|---|
| Collateral Damage `additional_costs` removed | 5 of 8 family scenarios failed, including the canary and the "exactly one" test |
| Collateral Damage `amount: 3 → 4` | the canary and shared-amount scenarios observed the wrong life total |
| Improvised Club disjunction collapsed to creature-only | `q99_sacrifice_damage_improvised_club_accepts_either_an_artifact_or_a_creature` failed with "illegal or stale object payment" on the artifact leg |

## Tests

`tricerules-core/tests/scenario/q99_batch_b.rs` — 8 actual-card scenarios.
`tricerules-cards/tests/q99_batch_b.rs` — 2 registry tests.

Scenario coverage: cost paid before resolution, each member's printed amount, the creature-target leg
of "any target", exactly-one-sacrifice rejection at zero and two, the artifact-only filter rejecting a
creature, both branches of the disjunction, the stale-target path (cost stays paid, no damage), and
the printed mana value of every member.

## Presentation

Each map spans the additional-cost line to `/faces/0/additional_costs/0` and the damage line to
`/faces/0/spell_effect/0`.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran **once for the whole queue-v99 batch** on the final bytes:

- Gate `verify-96829eaa-f4ba-499f-a835-cbe397dbc9c5`, **Status Pass, ExitCode 0**.
- Batch `queue-v99` consolidated: this family plus the other two queue-v99 families, 13 cards.
- Environment, `git diff --check`, CardData, the card-data dependency boundary, five package format
  checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,224 tests passed, 0 failed.**
- `scripts/check-card-evidence.ps1` also passed: 3668 direct-RON review maps and their executable
  test references.
- Product commit `257b5754d`; product-bytes remote `257b5754d5e69f50a6b36ecb4f6e08f6fc465a51` on
  `origin/card-campaign`, verified by `git fetch` + `git rev-parse`.

## Evidence and limitations

- Scenario file registered in `tricerules-core/tests/scenario.rs`; registry file in
  `tricerules-cards/tests/suites/mechanic_registry.rs`.
- `AdditionalCost::SacrificePermanent` has **no** presentation node of its own:
  `visit_face_presentations` emits nodes only for cast-cost groups, effects, programs and
  abilities. The review-map `additional_costs/0` pointer resolves against the typed definition, which
  is what the map is for; it is not a rendering claim.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy, no face-down state, no replacement effect, no combat-role dependency.
