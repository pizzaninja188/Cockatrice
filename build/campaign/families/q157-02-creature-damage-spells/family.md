# q157-02-creature-damage-spells (5 cards)

## Selection

Queue-v157 family 2. The stable typed shape is one spell instruction that deals damage to a
creature, with the printed amount source and rider. Shipped analogues: Huatli's Final Strike (pump
then power damage), Turn to Slag (damage then destroy attached Equipment), Chandra's Outrage
(creature damage plus that creature's controller), and Rumbling Rockslide (damage equal to the
number of your lands).

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see `../../queue-v157/revalidation.tsv`. That
file is the pre-implementation admission snapshot (all `PASS`). The companion
`revalidation-post-implementation.tsv` intentionally shows `FAIL` on the absence checks
(`impl_now`, `map_now`, `checklist_now`) because those checks pass only while the card is still
absent; it is not a failed gate.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 5e419975-e054-4c35-8845-a08589ebb08f | Ambuscade | {2}{G} | Instant | Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature an opponent controls. |
| dcddeac9-8de7-4347-a956-522f4f2fc63b | Blastfire Bolt | {5}{R} | Instant | Blastfire Bolt deals 5 damage to target creature. Destroy all Equipment attached to that creature. |
| b6a89457-1581-46d4-b75b-c5b8704d9f6f | First Volley | {1}{R} | Instant — Arcane | First Volley deals 1 damage to target creature and 1 damage to that creature's controller. |
| 13613f6e-a6e4-4493-b029-8ec11610c29f | Ground Assault | {R}{G} | Sorcery | Ground Assault deals damage to target creature equal to the number of lands you control. |
| 577554de-78c3-4fa2-a866-06b80280bc97 | Stonefury | {3}{R}{R} | Instant | Stonefury deals damage to target creature equal to the number of lands you control. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v157/families/q157-02-creature-damage-spells/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Pinned ruling counts: **1 / 2 / 0 / 0 / 1**.

## Rulings

- Ambuscade (2017-07-14): if the creature you control leaves before resolution, the spell has no
  effect and no damage is dealt; if the opponent's creature leaves instead, your creature still gets
  +1/+0 even though it won't deal damage.
- Blastfire Bolt (2014-07-18): any creature is a legal target, with or without Equipment; an illegal
  target at resolution means no damage and no Equipment destruction.
- Stonefury (2015-08-25): count the lands you control as Stonefury resolves. Ground Assault prints
  the identical clause, so the same count-at-resolution rule applies.

## The stable typed shape

1. Ambuscade: `PumpTarget(+1/+0, Chosen(Creature, You))` then
   `CreatureDealsDamageEqualToPower(source: Chosen(Creature, You), target: Chosen(Creature, Opponent))`,
   with two target groups (the first bound to both effects, the second only to the damage).
2. Blastfire Bolt: `DamageTarget(5, Creature)` then
   `DestroyAttached(kinds: [Equipment])` against the same target.
3. First Volley: `DamageTarget(1, Creature)` then
   `DamagePlayer(1, ControllerOfTargetGroup(group_index: 0))`; the controller recipient is evaluated
   from the same target at resolution.
4. Ground Assault / Stonefury: `DamageTarget(Count(BattlefieldPermanents(controller: Controller,
   Land)), Creature)` with one required creature target; the count is read at resolution.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Ambuscade | Huatli's Final Strike | none beyond name: identical {2}{G} instant, +1/+0 and power-damage text |
| Blastfire Bolt | Turn to Slag | instant instead of sorcery; {5}{R} instead of {3}{R}{R}; both deal 5 |
| First Volley | Chandra's Outrage | 1 and 1 instead of 4 and 2; Arcane subtype |
| Ground Assault | Rumbling Rockslide | {R}{G} instead of {3}{R}; both are sorceries with the same clause |
| Stonefury | Rumbling Rockslide | {3}{R}{R} instead of {3}{R}; instant instead of sorcery |

## Canaries and tests

- Simplest canary: **First Volley** — 1 damage to the creature and 1 to its controller; a player is
  not a legal target.
- Hardest canary: **Ambuscade** — separate controller scopes for the two target groups, pump then
  power damage; a stale opposing target still gets the pump.
- `scenario q157_batch_a::q157_damage_canary_simplest_first_volley_hits_creature_and_controller`
- `scenario q157_batch_a::q157_damage_canary_hardest_ambuscade_pumps_then_deals_its_power`
- `scenario q157_batch_a::q157_damage_ambuscade_keeps_the_pump_when_the_opposing_target_leaves`
- `scenario q157_batch_a::q157_damage_ambuscade_has_no_effect_when_your_creature_leaves`
- `scenario q157_batch_a::q157_damage_blastfire_bolt_targets_a_bare_creature_and_fizzles_a_stale_target`
- `scenario q157_batch_a::q157_damage_blastfire_bolt_deals_five_and_destroys_each_attached_equipment`
- `scenario q157_batch_a::q157_damage_ground_assault_and_stonefury_scale_with_your_lands`
- `scenario q157_batch_a::q157_damage_spells_fizzle_stale_sole_targets`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q157_batch_a::q157_damage_cards_match_the_printed_effect_and_targeting`
- `mechanic_registry::q157_batch_a::q157_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all eleven definitions absent:
  `build/campaign/queue-v157/evidence/q157-red-scenario.log` (0/18 passed) and
  `q157-red-registry.log` (4/5 failed).
- Restored-focused green on the same final bytes: scenario **18/18**, registry **5/5**;
  retained as `evidence/q157-green-scenario.log` and `evidence/q157-green-registry.log`.
- Preparation batch `prepare-card-batch-d0049aef-d5d7-4c5d-8cf5-6ebe307afc38` PASS: formatting,
  canonical IDs, conformance, 23 exact tests, authoring lint, 11 direct-RON maps and checklist
  validation.
- Metadata Refresh `card-data-c33972ee-041b-4203-93d0-32eee6e73f9f` added exactly eleven
  fingerprint rows and eleven checklist flips (6,728 → 6,739); the preparation refresh
  `card-data-acaa1e19-b67d-49ae-a1cb-8713bad09ba6` was idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 115.1/601.2c (targets and target-group scope), 120.3 (damage), 205.3 (the Arcane subtype),
301.5/702.6 (Equipment), 608.2b (stale targets), 608.2h (counts read at resolution),
611.2a/613.4c/514.2 (pump until end of turn), 701.8 (destroy). All five are Commander-legal normal
single-face cards. No engine, protobuf, relay or client change.

## Review and gate

Round 1: three independent read-only reviewers, one per family, against the frozen bundles. All
returned CHANGES REQUIRED with blocking evidence-coverage findings (token status, final-byte red,
Blastfire/Ambuscade/Ground-Assault branches, ExactCount and no-payer paths). The fixes were
re-gated through the preparation batch and frozen again.

Round 2 (delta review): **APPROVED** for each family against final bundles
`review-bundle-q157-01-flashback-compositions` (SHA-256
`972c21885069b8cb3b9d343f14896135fe29eb841a6329afe33cfed98ec88a31` before the accepted-nit
evidence edits), `review-bundle-q157-02-creature-damage-spells`
(`c02eac3b231243cd3c29e0e2779f43a0d554033b74eb138390cbfcd5f67cff44`) and
`review-bundle-q157-03-tap-creature-self-pump`
(`ae2b20d5dfb155b0b96c630d19dda66b976986d01e1f13a5988c00ddc8976753`). The delta review found no
blocking defects. Accepted non-blocking nits and fixes: added independent token-status assertions
for the flashback copies, regenerated red/green evidence on the final test bytes, corrected family
links and difference rows, described the new map fixtures instead of using generic text, and
removed map fixtures that named cards the test does not execute. These are evidence and wording
corrections only; no card definition or test expectation changed after the delta approval.

Final post-nit bundle: `review-bundle-q157-02-creature-damage-spells-final`, SHA-256
`9e1596e612c99ea288bcc49f270da5686587b38c267dd520ab685b1229960b5a`.

Batch queue-v157 covered `q157-01-flashback-compositions`, `q157-02-creature-damage-spells`
and `q157-03-tap-creature-self-pump` (11 cards; the eight-card protection-quality cohort was
ejected to issue #558).

Batch gate `verify-2048026d-a121-45ba-8e96-d3660eba95a6` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,724 passed / 0 failed / 1
ignored across 21 suites** (the prior 13,701 baseline plus the twenty-three new q157 tests). The
gate included CardData, the dependency boundary, every package format check, all-target Clippy and
the full Rust suite. Product commit `2c2e9d090`; `origin/card-campaign` matched
`2c2e9d09095919ba757de1aa3b36a1a7665b6e77` after the push.
