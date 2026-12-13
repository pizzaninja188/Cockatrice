# q148-02-x-target-damage

Three spells that deal an announced X to one target. Heat Ray is the single-clause creature-only
shape; Death Grasp and Swallowing Plague add the printed matching X life gain, and Swallowing
Plague prints the Arcane subtype. Every node is shipped typed support: `DamageTarget(amount: X)` and
`GainLife(amount: X)`. No engine change.

## Cards

| Card | Oracle ID | Cost | Type line | Oracle text (summary) |
|---|---|---|---|---|
| Heat Ray | `76ec76b9-da0f-4b9d-ad0a-d734052a5f2b` | `{X}{R}` | Instant | deals X damage to target creature |
| Death Grasp | `a2335149-d2db-48c1-9699-0df8ce12d4dd` | `{X}{W}{B}` | Sorcery | deals X damage to any target; you gain X life |
| Swallowing Plague | `91cac048-90ca-41bc-9177-56c78453c4a2` | `{X}{B}{B}` | Sorcery — Arcane | deals X damage to target creature and you gain X life |

Exact source: `build/campaign/queue-v148/families/q148-02-x-target-damage/source/` from the pinned
bulk SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`; no pinned ruling
for any of the three.

## The stable typed shape

1. `spell_effect[0] == DamageTarget { amount: Amount::X, target: ObjectFilter { kind: Creature |
   AnyTarget } }` (CR 107.3, 115.1a, 120.2b, 608.2b, 704.5g).
2. Death Grasp and Swallowing Plague add `GainLife { amount: Amount::X, who: Controller }` as a
   separate instruction (CR 119.3, 608.2c).
3. No face-level presentation mapping: a physical spell is rendered by its printed card; the engine
   face name is the stack identity.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Heat Ray | Flame Slash creature-only damage + Blaze X | announced X, Instant |
| Death Grasp | Blaze X any-target + sorin, grim nemesis X life | white/black cost, matching X life |
| Swallowing Plague | Heat Ray shape + X life | Arcane subtype, black cost |

## Canaries and tests

- Simplest canary: **Heat Ray** — pays `{X}{R}`, surfaces `X = 1` on the stack and deals exactly 1.
- Hardest canary: **Death Grasp** — X=4 to a player and X=3 to a creature; the controller gains
  the same X each time.
- Shared coverage: `q148_x_damage_heat_ray_rejects_noncreature_targets` (target filter, mana kept),
  `q148_x_damage_heat_ray_with_x_zero_deals_no_damage_but_resolves` (CR 107.3 X=0, target
  survives), `q148_x_damage_heat_ray_fizzles_when_its_only_target_leaves` (CR 608.2b, the stale
  target object takes no damage), `q148_x_damage_swallowing_plague_fizzles_without_gaining_life`
  (a separate X life instruction does not run on an illegal sole target),
  `q148_x_damage_swallowing_plague_gains_x_when_the_creature_dies`.
- Scenario: `tricerules-core/tests/scenario/q148_batch_b.rs`; registry:
  `tricerules-cards/tests/q148_batch_b.rs` (identity, fingerprints, X damage/life shape).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the cards absent: all 24 batch tests failed (exit 101); deck construction
  aborts on the first missing card with `MissingCard("heat_ray")`
  (`build/campaign/queue-v148/evidence/q148-red.log`).
- Focused green: scenario **24/24**, registry **11/11**
  (`q148-scenario-green.log`, `q148-registry-green.log`).
- Preflight logs: `q148-fmt-core.log`, `q148-fmt-cards.log`, `q148-clippy.log`,
  `q148-map-evidence.log`, `q148-metadata-check.log`, `q148-diff-check.log`, all exit 0.
- Metadata Refresh added the three fingerprint rows and checklist flips with no unrelated drift.

## Review

Round 1 on frozen bundle `review-bundle-q148-02-x-target-damage`
(`4c4e4566034d0720ed5ce00083833e4e1f9ce3c3e6c15c5c1048da7ae1d1bc4d`): **changes required,
test/evidence only**. The Heat Ray fizzle test asserted an untargeted survivor rather than the
stale target; no fizzle evidence existed for the separate X life gain; and the family record
claimed per-card red evidence although the fixture aborts on the first missing card. The fizzle
test now asserts the stale target's damage and zone plus the spell's graveyard zone, a new
Swallowing Plague fizzle test asserts the controller's life is unchanged, and the record states the
first-missing-card red. Round 2 delta review on
`review-bundle-q148-02-x-target-damage-final`
(`b785c5b48aead5c98d4d491fc3659b664e5460271f413b45e191083818ed084f`): **APPROVED**, no blocking
defects. Accepted nits: a stale Death Grasp comment, the self-fulfilling zone assertion in the
fizzle fixture, and map/registry message wording; the comment and wording were corrected after
approval with no semantic change.

## Batch

queue-v148 consolidated full gate `verify-5f6d4ff3-5cc8-4091-a8c5-75b946f2ea0d`, exit 0:
**13,541 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v148 families
(q148-01, q148-02, q148-03; 13 cards). The gate included CardData, the dependency boundary, every
package format check, all-target Clippy and the full Rust suite. Product commit `3c407b5e8`;
`origin/card-campaign` matched `3c407b5e8779e23a41d349811b150353e4138527` after the product push.
