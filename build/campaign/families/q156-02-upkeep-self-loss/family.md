# q156-02-upkeep-self-loss (4 cards)

## Selection

Queue-v156 family 2. The stable typed shape is one `AtBeginningOfUpkeep` trigger scoped to the
source's controller whose only instruction is either `DamagePlayer` or `LoseLife` with a printed
recipient. Shipped analogues: Nettletooth Djinn and Serendib Efreet for controller damage,
Phyrexian Arena for controller life loss, and Dry Spell/Famine for each-player damage.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see `../queue-v156/revalidation.tsv`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| 4e81596c-9225-43d1-bd35-798212144f2c | Juzám Djinn | {2}{B}{B} | Creature — Djinn | 5/5 | At the beginning of your upkeep, this creature deals 1 damage to you. |
| 418be12f-b40a-4018-86c1-98c9000a999a | Moroii | {2}{U}{B} | Creature — Vampire | 4/4 | Flying / At the beginning of your upkeep, you lose 1 life. |
| 7e8d40fd-c324-4ec2-897d-b46368b050e6 | Benthic Djinn | {2}{U}{B} | Creature — Djinn | 5/3 | Islandwalk / At the beginning of your upkeep, you lose 2 life. |
| 77275fc5-5f70-4d7f-938e-f32b5c19c532 | Rumbling Slum | {1}{R}{G}{G} | Creature — Elemental | 5/5 | At the beginning of your upkeep, this creature deals 1 damage to each player. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v156/families/q156-02-upkeep-self-loss/`, copied from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. None has a card-specific pinned ruling (0 / 0 / 0 / 0).

## The stable typed shape

1. `triggered_abilities[0].trigger == AtBeginningOfUpkeep { player: Controller }` — it fires only
   on the source controller's upkeep (CR 503.1, 603.2).
2. Juzám Djinn and Rumbling Slum use `DamagePlayer` (CR 120.3); Moroii and Benthic Djinn use
   `LoseLife` (CR 119.3). The distinction is tested with a prevention shield: the shield absorbs
   Juzám Djinn's damage but cannot replace life loss.
3. Recipients are `Controller` for Juzám Djinn/Moroii/Benthic Djinn and `EachPlayer` for Rumbling
   Slum; the latter is tested in a three-player game.
4. Moroii prints `Keyword::Flying`; Benthic Djinn prints `Evasion::Landwalk { land_subtype: "Island" }`.
   Both are static printed characteristics, not part of the upkeep trigger.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Juzám Djinn | Nettletooth Djinn / Serendib Efreet | 5/5 for {2}{B}{B}; no evasion; damage to controller |
| Moroii | Phyrexian Arena's controller `LoseLife` | creature with flying; one life |
| Benthic Djinn | Moroii | islandwalk; two life; 5/3 body |
| Rumbling Slum | Dry Spell/Famine `DamagePlayer(EachPlayer)` | creature; one damage to every player |

## Canaries and tests

- Simplest canary: **Moroii** — verify no trigger on the opponent's upkeep, then exactly one life
  lost on its controller's upkeep while the opponent is untouched; flying is printed.
- Hardest canary: **Juzám Djinn** — a prevention shield added on the controller's upkeep absorbs
  the one damage, proving the printed instruction is damage rather than life loss.
- `scenario q156_batch_a::q156_upkeep_canary_simplest_moroii_loses_one_life_only_on_its_controllers_upkeep`
- `scenario q156_batch_a::q156_upkeep_canary_hardest_juzam_djinn_deals_preventable_damage`
- `scenario q156_batch_a::q156_upkeep_cards_apply_the_printed_recipient_and_amount`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_identity_matches_the_pinned_bulk`
- `mechanic_registry::q156_batch_a::q156_upkeep_cards_use_the_printed_upkeep_instruction`
- `mechanic_registry::q156_batch_a::q156_reuse_cohort_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all fourteen definitions absent:
  `build/campaign/queue-v156/evidence/q156-red-scenario.log` (0/15 passed; every case, including
  Moroii and Juzám Djinn, fails with `MissingCard`) and `q156-red-registry.log`.
- Final-byte green: scenario **15/15** q156 tests, registry **5/5** q156 tests.
- Preparation batches `prepare-card-batch-e38ebd6d-287e-4309-bdb5-d9f5e269ba46` and the final
  `prepare-card-batch-d5d6482f-faec-4891-b69c-342a8c9995ad` PASS: formatting, canonical IDs,
  conformance, 20 exact tests, authoring lint and all 4,345 preparation maps.
- Metadata Refresh `card-data-1bc9efd5-c4b3-4338-9804-e46a00da972b` first added the fourteen rows
  and flips for the whole batch; later prepare refreshes (`card-data-d98af18a-f3d8-4c15-8100-5c1bd497ecca`
  last) were idempotent. No unrelated drift.
- `git diff --check` PASS.

## MTG applicability

CR 503.1 (upkeep step), 603.2 (triggered abilities), 119.3 (life loss), 120.3 (damage), 614.1a/615.1
(prevention), 702.9 (flying) and 702.14 (landwalk). All four are Commander-legal normal single-face
creatures.

## Review and gate

Round 1 independent review of frozen bundle `review-bundle-q156-02-upkeep-self-loss` (SHA-256
`c19fe269de90bf1d41a77417653a16c199d2d3d84ebfb6f1c7b4d84a19474dd6`): **APPROVED**, no blocking
defects. Accepted non-blocking nits and fixes: the Juzám Djinn map citation now matches a shared
test that includes Juzám Djinn; the Moroii canary now asserts that passing the opponent's whole
upkeep still does not trigger the controller-scoped ability; the red-evidence wording was corrected
to the final fifteen-test run; and the metadata-refresh attribution now names the first applying
refresh and the final idempotent refresh. Optional additional shield coverage for the other three
cards was accepted as non-blocking because the registry test pins damage-versus-life-loss per card.
No card definition changed after review.

Final post-nit bundle: `review-bundle-q156-02-upkeep-self-loss-final`, SHA-256 `3836dd5ece6756335bd629e030965d9cffe42487178adfe3d88f63b99a36d6c0`.

Batch final gate `verify-d10ce712-4cc9-4c2c-ab83-2d93e12ebc35` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,701 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `573c7c099`;
`origin/card-campaign` matched `573c7c09945dd5aa5447b4f62443523b2fda0e53` after the push.
