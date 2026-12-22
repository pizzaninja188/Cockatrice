# q141-01-divided-damage

Three red sorceries whose shared typed shape is one fixed-amount
`DamageTargets(amount: N, target: (), division: ChooseAtCast)` instruction with a `min: 1` /
`max: 3` target group. Twin Bolt and Forked Bolt ship the same instruction at one-or-two targets;
Chandra's Pyrohelix ships the same cast-time division. Fireball uses even division at
resolution and is not an analogue for this shape.

## Cards

| Card | Oracle ID | Cost | Damage |
|---|---|---|---|
| Arc Lightning | `5acc8b39-3c3e-4012-8cfd-ac3c2c4ca982` | `{2}{R}` | 3 |
| Flames of the Firebrand | `bc32c24f-2f2a-4125-917c-60d425166640` | `{2}{R}` | 3 |
| Magic Missile | `e48b8d78-3f8b-4bf8-853a-76c435bc31f0` | `{1}{R}{R}` | 3 |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v141/families/q141-01-divided-damage/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**2 / 1 / 2**.

## Rulings

- **Arc Lightning** (2014-09-20): the number of targets and the division are chosen as the spell
  is cast; each target must receive at least one damage. If some targets are illegal at resolution
  the original division still applies, but illegal targets receive none; if every target is
  illegal the spell does not resolve.
- **Flames of the Firebrand** (2012-07-01): the division is fixed at cast, not at resolution; the
  three printed profiles are 3, 2+1, or 1+1+1.
- **Magic Missile** (2021-07-23): the division is chosen at cast, each target receives at least
  one, and surviving targets keep their share when others become illegal. Its "This spell can't
  be countered." is a static ability (CR 113.6g), not a replacement of the damage.

## The stable typed shape

1. Index 0: `DamageTargets` with the printed fixed `Amount`, default `target: ()`
   (`TargetKind::AnyTarget`) and `division: ChooseAtCast`.
2. Target group: `min: 1`, `max: 3`, `effect_indices: [0]`. A four-target cast is rejected; an
   allocation containing zero is rejected; the allocations must sum to the printed amount
   (CR 601.2d).
3. Magic Missile adds the shipped `SpellCannotBeCountered` static on presentation line 1.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Arc Lightning | Twin Bolt's `DamageTargets(amount: 2)` and one-or-two group | `{2}{R}`, amount three, one-to-three group |
| Flames of the Firebrand | Arc Lightning | identical shape; only the name and art differ |
| Magic Missile | Arc Lightning's divided damage + Dovin's Veto's uncounterable static | `{1}{R}{R}`, adds the static on line 1 |

## Canaries and tests

- Simplest canary: **Arc Lightning** — two targets receive exactly 2 and 1 and survive on a 9/9.
- Hardest canary: **Magic Missile** — a Counterspell resolves but the spell still deals its
  printed 3 because it can't be countered.
- Tests: `tricerules-core/tests/scenario/q141_batch_a.rs` (five divided-damage scenarios) and
  `tricerules-cards/tests/q141_batch_a.rs` (identity, fingerprint and typed-shape checks).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`; preparation check
  `card-evidence-71cf4647-2add-46ad-8b0f-836e846e04e3`.

## Evidence

- Red with `arc_lightning.ron` absent: the canary fails at `missing card data arc_lightning`,
  exit 101 (`build/campaign/queue-v141/evidence/q141-red.log`).
- Green: **15/15** batch scenarios (`q141-scenario-green.log`) and **5/5** registry tests
  (`q141-registry-green.log`).
- Preparation: formatting (`q141-fmt.log`), focused Clippy (`q141-clippy.log`), review-map/test
  reference check (`q141-evidence-check.log`).
- Metadata Refresh added exactly nine fingerprint rows and nine checklist flips for the batch
  (`build/verification-logs/card-data-e41c0309-a705-41f3-aa2f-a6c663c97e25/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q141-01-divided-damage`
(SHA-256 `658533313a6e27c4f6cc1700f4fcc4d2462d8fb47ee7a3c91c49d79076b70f6a`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: the Fireball analogue claim was removed (it uses
even division at resolution, not the choose-at-cast shape); revalidation was rerun after the maps
and checklist existed; review-map fixtures were narrowed to the tests that actually execute each
card; the scenario header no longer lists the four ejected any-number cards; the preparation
citation was refreshed. Deferred optional coverage: a 1+1+1 three-target cast, a player-target
division, and per-map targeting references.

## Batch

Queue-v141 consolidated full gate `verify-6a34d883-3df2-487f-aeea-7644d61de7d0`, exit 0:
**13,408 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v141
families (9 cards; `q141-01-divided-damage`..`q141-03-cant-block-cantrip`). Product commit
`e089c16b7`; remote `e089c16b739cdbbe5917010406325fd959a20762`. The gate ran on the frozen
reviewed tree and the product commit captures those exact bytes.

## MTG applicability

All three cards are Commander-legal. CR 115.1/115.3 (targets), 120.3 (damage), 601.2d (cast-time
division and positive allocation), 608.2b (stale targets) and 113.6g (Magic Missile's
uncounterable static). Manual/GUI acceptance is **N/A**; the cards reuse the shipped
damage-division and uncounterable prompts.
