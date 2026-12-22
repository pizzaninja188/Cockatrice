# queue-v116 family 02 — independent pump instances

Four instant-speed P/T modification spells that print two or three separate `target creature`
instances; one also prints a mandatory additional sacrifice cost.

## Delivery summary

| Item | Value |
|---|---|
| Family | q116-02-independent-pump-instances |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v116/` |
| Batch | queue-v116, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-a16b4134-d2fd-4c43-910f-5e7f5bc0a9c4` exit 0; 12,870 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Printed instances |
|---|---|---|---|---|
| Bounty of Might | `6f067bfd-1c59-463f-99e1-61161b43b405` | `{4}{G}{G}` | Instant | three × target creature gets +3/+3 |
| Seeds of Strength | `dd3d4d96-1e88-49e1-8276-7f62c22ad91a` | `{G}{W}` | Instant | three × target creature gets +1/+1 |
| Martial Glory | `e8aa12f8-8922-41ed-8cdb-219c9e4b9e36` | `{R}{W}` | Instant | target creature gets +3/+0; target creature gets +0/+3 |
| Wicked Reward | `7aad0a80-cf7b-4224-8e72-d611e0be3383` | `{1}{B}` | Instant | as an additional cost to cast this spell, sacrifice a creature; target creature gets +4/+2 |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v116/families/02-independent-pump-instances/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 1 / 1 / 2**.

| Ruling | Disposition |
|---|---|
| Bounty of Might 2018-10-05: the same creature may be chosen for multiple instances; three different creatures, +6/+6 plus +3/+3, or one +9/+9 | **EXERCISED** by `q116_pump_canary_hardest_bounty_of_might_stacks_three_instances_on_one_creature` |
| Seeds of Strength 2005-10-01: the same creature may be chosen for multiple instances; split or all three on one | **EXERCISED** by `q116_pump_seeds_of_strength_splits_three_instances` (three different creatures) and the shared group mapping |
| Martial Glory 2013-01-24: the same creature may be chosen for both targets, or two different creatures | **EXERCISED** by `q116_pump_canary_simplest_martial_glory_uses_two_independent_targets` (two different creatures) |
| Wicked Reward 2013-04-15: exactly one creature must be sacrificed; no more, no fewer | **EXERCISED** by `q116_pump_wicked_reward_requires_and_sacrifices_exactly_one_creature` and `q116_pump_wicked_reward_cannot_cast_without_a_creature` (the only creature on the board cannot also serve as the additional sacrifice) |
| Wicked Reward 2013-04-15: players can respond only after the spell is cast and all costs are paid | **EXERCISED** — the scenario asserts the victim is already in the graveyard when the spell's effect resolves and the spare creature is untouched |

## The stable typed shape

One `SpellEffectKind::PumpTarget` per printed instance, each bound to its own `TargetGroupDef`
(`min: 1, max: 1`, one `effect_indices` entry). Bounty of Might and Seeds of Strength therefore have
three groups; Martial Glory has two; Wicked Reward has one group after Deadly Dispute's
`cast_cost_groups` sacrifice option. The same target may be chosen in different groups because the
engine enforces uniqueness only within one group (CR 601.2c). This is deliberately not the
single-shared-group shape that would collapse the instances into one target. Shipped analogues:
Badlands Revival (multiple target groups), Brute Force (single pump instance), Altar's Reap / Deadly
Dispute (additional sacrifice cost).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Bounty of Might | Brute Force + Badlands Revival | Three identical instances; three groups; six mana | `q116_pump_canary_hardest_bounty_of_might_stacks_three_instances_on_one_creature`, `q116_pump_bounty_partial_stale_target_still_applies_to_legal_instances` |
| Seeds of Strength | Brute Force + Badlands Revival | Three +1/+1 instances; three groups; two mana | `q116_pump_seeds_of_strength_splits_three_instances` |
| Martial Glory | Brute Force + Badlands Revival | Two different values, one per group | `q116_pump_canary_simplest_martial_glory_uses_two_independent_targets` |
| Wicked Reward | Deadly Dispute + Brute Force | Mandatory creature-only sacrifice; one pump target | `q116_pump_wicked_reward_requires_and_sacrifices_exactly_one_creature`, `q116_pump_wicked_reward_cannot_cast_without_a_creature` (the only creature on the board cannot also serve as the additional sacrifice) |

Reused evidence: the analogues own the pump effect, the multi-group targeting contract and the
additional-cost payment contract. This family adds the exact printed instance counts, values and
target scopes. No family card uses a new primitive or composition.

Gaps: no engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Martial Glory** — two independent instances with different values.
- Hardest: **Bounty of Might** — three same-object instances stacked through separate groups.

## Intended red, then green

- **Focused red before any family RON existed:** `q116_` — 17 of 17 scenarios failed with the
  twelve queue-v116 RONs absent; most fail directly with `MissingCard` and the rest are downstream
  panics.
- **Formal red on the final bytes with all twelve queue-v116 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **17 of 17** failed; Cargo exited 101.
  `evidence/red-registry-all-ron-absent.log` — **4 of 5** failed (pre-refresh fingerprint red:
  `evidence/red-registry-before-metadata.log`). All RONs restored byte-identically.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (17 passed, exit 0) and
  `evidence/full-green-registry.log` (5 passed, exit 0). Per-family green:
  `evidence/green-pump-canaries.log` (2 passed) and `evidence/green-pump-family.log` (6 passed).

## Probes run

| Probe | Observed red |
|---|---|
| Martial Glory second instance `+0/+3` → `+0/+2` | canary failed on the second creature's toughness (`evidence/probe-pump-martial-toughness.log`) |
| Bounty of Might third instance `+3/+3` → `+4/+3` | canary failed on the stacked power (`evidence/probe-pump-bounty-third-instance.log`) |

## Tests

- `tricerules-core/tests/scenario/q116_batch_a.rs` — six family-02 scenarios including both canaries,
  a stale-instance path that leaves the legal instances applying, and the mandatory-sacrifice
  rejection path.
- `tricerules-cards/tests/q116_batch_a.rs` — the pump shape registry test (one group per instance),
  batch identity test and fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Bounty of Might | 1–3 | `/faces/0/spell_effect/0..2`; `/faces/0/targeting` |
| Seeds of Strength | 1–3 | `/faces/0/spell_effect/0..2`; `/faces/0/targeting` |
| Martial Glory | 1–2 | `/faces/0/spell_effect/0..1`; `/faces/0/targeting` |
| Wicked Reward | 1–2 | `/faces/0/cast_cost_groups/0`; `/faces/0/spell_effect/0`; `/faces/0/targeting` |

No `Fallback` and no fragment selector. Presentation audit reported `problems: 0`.

## Fingerprints

The shared queue-v116 refresh (`build/verification-logs/card-data-8ccae65b-b80b-422f-badd-46777c648d20/`)
added the four family rows and checklist flips, no unrelated drift.

## Batch gate

`verify-a16b4134-d2fd-4c43-910f-5e7f5bc0a9c4` exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **12,870 tests passed,
0 failed** across 21 test suites, including CardData, the dependency boundary, all five package
format checks, all-target Clippy and the full Rust suite. This is the queue-v116 consolidated gate
covering `01-dies-trigger-riders..03-artifact-entry-draw` (12 cards). No engine, protobuf, relay or
client file changed. Product commit `9b078273b`; remote `9b078273b90893d29ccb8d8628911a5ea2bb41cc`.

## Independent review

Round 1 on bundle `467b24b9252ab509fb1413c5d2ae0b1f0d1b0af5be7b0588eeb9c2d8ce3f0ff4`
approved the family with **no blocking defects**. Accepted evidence nits were fixed (evidence and
clerical only; no round 2 review required):

- focused-red wording now states "RONs absent" and distinguishes direct `MissingCard` failures from
  downstream panics;
- the stale-instance and mandatory-sacrifice test claims were reworded to match what each scenario
  actually proves;
- the "printed instances" table entry for Wicked Reward now separates its cost clause from its one
  pump target instance.

Deferred non-blocking coverage notes: Bounty of Might already exercises same-target-across-groups,
so a duplicate Martial Glory stacking assertion was not added; no end-of-turn expiry assertion was
added because the shared pump layer coverage owns that behavior.

## MTG applicability

Commander-legal. CR 115.1/601.2c (separate target instances; uniqueness is per instance),
118.8/601.2f-h (additional costs paid before casting), 608.2b (a stale instance does not stop the
other instances), 611.2a/613.4c/514.2 (until-end-of-turn layer-7c pump) and 701.21 (sacrifice) are
cited in the RON comments or scenario header. No client, networking, privacy or physical-identity
surface changed, so manual/GUI acceptance is **N/A**; actual-card engine scenarios are the
applicable evidence.
