# q169-03-sacrifice-land-spells (3 cards)

## Selection

Queue-v169 family 3, three cards. The stable typed shape is a mandatory additional cost
`additional_costs: [SacrificePermanent(filter: (kind: AnyPermanent, controller: You,
permanent_types: [Land]))]` followed by a shipped removal payload: `Destroy(Chosen(AnyPermanent
Land))` plus a land target group for Raze, `DamageTarget(amount: 5, target: (kind: Creature))` for
Magma Rift, and `DamageTarget(amount: 3, target: (kind: AnyTarget))` for Shard Volley. Shipped
analogues: Infernal Plunge/Final Flare's mandatory `SacrificePermanent` additional cost, Sinkhole's
`Destroy` land target, Witchstalker Frenzy's 5-damage creature payload and Lightning Bolt's
`DamageTarget(AnyTarget, 3)`. No new typed contract.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v169/revalidation.tsv` (all `PASS`). All three were near-miss rows whose missing
printed line was the additional land-sacrifice cost.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| 02fde433-955d-49df-bd72-270b6feac9e7 | Raze | {R} | Sorcery | | As an additional cost to cast this spell, sacrifice a land. / Destroy target land. |
| 0996d48a-f92a-4aaf-b8a3-f7ec8ff986ca | Magma Rift | {2}{R} | Sorcery | | As an additional cost to cast this spell, sacrifice a land. / ~ deals 5 damage to target creature. |
| 3d19ab38-fb32-4f2b-b68c-28db4a6864c6 | Shard Volley | {R} | Instant | | As an additional cost to cast this spell, sacrifice a land. / ~ deals 3 damage to any target. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v169/families/q169-03-sacrifice-land-spells/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
Raze 0, Magma Rift 0, Shard Volley 0.

## Rulings and rules

Governing CR concepts: CR 118.8 and 601.2f-h (nonmana additional costs are paid while casting,
before the spell is complete on the stack), CR 701.21 (sacrifice), CR 115.1a/601.2c (target
announced at cast), CR 701.8 (destroy), CR 120.2b/120.3e (damage source and marked damage), CR
400.3 (owner's zone) and CR 608.2b (a spell whose sole target has left the battlefield does not
resolve, while costs already paid remain paid). No pinned ruling adds card-specific behavior.

All clauses are **EXERCISED** by actual-card scenarios:

- Exactly one controlled land must be sacrificed: casts with no land, with a nonland permanent
  chosen as the sacrifice, or with two sacrifice selections are rejected without spending mana or
  moving any permanent; a legal cast puts the chosen land into its owner's graveyard before
  resolution and leaves the spell on the stack.
- Raze destroys only a target land; a creature target is rejected without paying costs. Magma Rift
  targets only a creature; a player target is rejected without paying costs and deals exactly 5
  (lethal to 2/5, marked on 2/6). Shard Volley deals exactly 3 to a creature (destroys 2/2), a
  player (20 -> 17 life) and a 3-loyalty planeswalker (destroys it).
- Each spell's paid land sacrifice remains in the graveyard when its sole target departs before
  resolution; the spell fizzles, destroys/deals nothing, and goes to its owner's graveyard.

## The stable typed shape

All three faces have exactly one `additional_costs` entry:
`AdditionalCost::SacrificePermanent { filter }` with `kind: AnyPermanent`, `controller: You`,
`permanent_types: [Land]`. Raze has `spell_effect: [Destroy { subject: Chosen(filter) }]` plus an
explicit `targeting` group (`min: 1, max: 1`, `effect_indices: [0]`). Magma Rift has
`DamageTarget(amount: 5, target: (kind: Creature))`; Shard Volley has
`DamageTarget(amount: 3, target: (kind: AnyTarget))`. Printed types/costs: Raze {R} Sorcery, Magma
Rift {2}{R} Sorcery, Shard Volley {R} Instant; no keywords, activated, triggered or static
abilities.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Raze | Infernal Plunge/Final Flare `SacrificePermanent` cost + Sinkhole `Destroy` land | Additional cost filter is `permanent_types: [Land]`, controller You; `{R}` Sorcery; explicit land target group |
| Magma Rift | Infernal Plunge/Final Flare `SacrificePermanent` cost + Witchstalker Frenzy `DamageTarget(5, Creature)` | Additional cost sacrifices a land; `{2}{R}` Sorcery; creature-only target |
| Shard Volley | Infernal Plunge/Final Flare `SacrificePermanent` cost + Lightning Bolt `DamageTarget(3, AnyTarget)` | Additional cost sacrifices a land; `{R}` Instant; any target |

## Canaries and tests

- Simplest canary: **Raze** — casts for `{R}`, sacrifices the chosen controlled land as the
  additional cost, and destroys the target land into its owner's graveyard.
- Hardest canary: **Shard Volley** — casts for `{R}` with a land sacrifice and deals exactly 3
  damage to a creature, a player and a planeswalker.
- Remaining card: **Magma Rift** — casts for `{2}{R}` with a land sacrifice, deals exactly 5 to a
  target creature (2/5 dies, 2/6 survives with five marked damage), and rejects a player target
  without paying costs. Shared scenarios cover illegal payments (no land, nonland, two lands),
  illegal targets and stale-target fizzles for all three cards.
- `scenario q169_batch_a::q169_canary_simplest_raze_sacrifices_land_and_destroys_land`
- `scenario q169_batch_a::q169_canary_hardest_shard_volley_sacrifices_land_and_damages_any_target`
- `scenario q169_batch_a::q169_magma_rift_deals_five_to_target_creature_only`
- `scenario q169_batch_a::q169_sacrifice_land_spells_require_one_land_and_reject_other_payments`
- `scenario q169_batch_a::q169_raze_and_magma_rift_reject_illegal_targets_without_paying_costs`
- `scenario q169_batch_a::q169_sacrifice_land_spells_fizzle_stale_target_but_keep_paid_land`
- `mechanic_registry::q169_batch_a::q169_sacrifice_land_spells_match_printed_shape`
- `mechanic_registry::q169_batch_a::q169_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q169_batch_a::q169_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Historical intermediate red logs retained (`q169-red-simplest-canaries.log`: 0/3,
  `q169-red-hardest-canaries.log`: 0/3, `q169-red-remaining.log`: 8 passed / 7 failed on a
  15-test intermediate snapshot before the last two scenario tests were appended); they are
  superseded for final test bytes by the run below.
- Final test-byte focused red (`q169-red-final-scenario.log`, exit 101): all ten new definitions
  were temporarily absent and then restored byte-identically; 16 of 17 scenarios failed with
  `MissingCard`, including every family canary and
  `q169_soulblade_djinn_ignores_artifact_creature_spell_but_pumps_for_artifact`
  (`MissingCard("soulblade_djinn")`). The single passing test is the illegal-target rejection
  scenario whose `is_err()` also accepts `MissingCard`. Final green: scenario file **17/17**
  (`q169-green-scenario.log`) and registry **5/5** (`q169-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical card
  IDs, card conformance baseline, all 22 exact focused tests, authoring lint with `-D warnings`,
  and 4,487 direct-RON review maps with executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  10 fingerprint rows and 10 checklist flips (6860 -> 6870); no unrelated drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 10 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Raze maps line 1 to the additional land-sacrifice cost and line 2 to `Destroy` plus the land
target group; Magma Rift maps line 1 to the cost and line 2 to `DamageTarget(5, Creature)`; Shard
Volley maps line 1 to the cost and line 2 to `DamageTarget(3, AnyTarget)`. The sacrifice is a
casting cost selection (chosen land, exactly one) paid before priority returns; targets are
checked at cast and rechecked at resolution. No hidden information, network or client surface
changed; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 118.8, 601.2f-h, 701.21, 115.1a, 601.2c, 701.8,
120.2b, 120.3e, 400.3 and 608.2b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q169-03-sacrifice-land-spells`, SHA-256
`57700b4b6816e668fcccb88d941264846cdedde218b0a5afd2686c8dfb39be01`): **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence and no non-blocking nits. No
semantic rework or delta review. Evidence-only post-review update: added the final-test-byte full
red log and clarified historical intermediate-log wording; no RON, map, test or metadata changed.

Batch gate `verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q169-01-heroic-target-team-pump`..`q169-03-sacrifice-land-spells` (10 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**13,980 passed / 0 failed / 1 ignored across 21 suites** (the 13,958 baseline plus 22 new q169
tests: 17 scenario, 5 registry). Logs: `build/campaign/queue-v169/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-b4f876b1-b21f-4c33-8228-afa37bbdaa77/summary.json`. Product
commit `6c7a35e9c`; remote `origin/card-campaign` matched
`6c7a35e9cb4c9f22f6b69d9c831d41e54079a44c` after the push. Manual/GUI acceptance is **N/A**:
no interactive, networking, privacy or physical-identity surface changed.
