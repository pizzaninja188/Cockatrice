# q155-02-saga-repeated-chapters (3 cards)

## Selection

Queue-v155 batch 2, repeated-chapter Sagas. The stable typed shape is one Saga frame whose printed
chapter symbols repeat one instruction block: one `SagaChapter(chapters: [...])` trigger (or two
paired triggers) with the repeated block as existing typed instructions. Revalidated by Oracle ID
and printed name against the pinned bulk, live registry, maps, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv`; see `revalidation.tsv` under the queue packet.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| 83f426db-3b25-4407-afd0-0465e3900c24 | Year of Hell | {1}{U}{R} | Enchantment — Saga | I, II, III — Each player draws a card. This Saga deals 2 damage to each player. |
| 8b4bfdc5-8c0a-40c3-abbf-ada4a536dc34 | Summon: Choco/Mog | {2}{W} | Enchantment Creature — Saga Bird Moogle (3/3) | I, II, III, IV — Stampede! — Other creatures you control get +1/+0 until end of turn. |
| 96d1bfc1-b80f-466f-b07d-df1ab361e8e0 | Summon: G.F. Ifrit | {2}{R} | Enchantment Creature — Saga Demon (3/2) | I, II — You may discard a card. If you do, draw a card. III, IV — Add {R}. |

Canonical IDs: `year_of_hell`, `summon:_choco_mog`, `summon:_g.f._ifrit` (the Summon names keep
their colon and dots in the ID; RON/map files use the portable stems `summon_choco_mog` and
`summon_g_f_ifrit`). All are Commander-legal normal single-face Sagas. Choco/Mog and Ifrit are Saga
creatures (CR 715.1a), so their printed bodies and creature subtypes are part of the definition.

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v155/families/q155-02-saga-repeated-chapters/`, from the pinned bulk
`1cee09ee…` and pinned rulings `84f4c793…`. Year of Hell has no card-specific ruling. Choco/Mog's
and Ifrit's 2025-06-06 rulings are the generic Saga-creature rules plus Ifrit's "third and fourth
chapters are not mana abilities"; the `AddMana` effect resolves through the stack.

## The stable typed shape

1. One trigger covers all repeated chapters: Year of Hell `[1,2,3]`, Choco/Mog `[1,2,3,4]`, Ifrit
   two paired triggers `[1,2]` and `[3,4]`.
2. Year of Hell: `Draw(who: EachPlayer, count: 1)` then `DamagePlayer(amount: Fixed(2), who:
   EachPlayer)`. All players draw and take damage in the printed order.
3. Choco/Mog: `PumpAll` with `controller: YouControl`, `exclude_self: true`, +1/+0. The Saga
   creature itself is excluded; the pumps stack across chapters.
4. Ifrit: the `[1,2]` chapter is Abandon Attachments' optional-discard `IfResult` program; the
   `[3,4]` chapter is `AddMana(amount: (r: 1), retention: EndOfStep)`, reusing Burn, Burn, Tree and
   Fern chapter III. Even though the add-red chapters are not mana abilities, the typed `AddMana`
   resolving effect is the shipped shape.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Year of Hell | Dakmor Plague / Dry Spell (`DamagePlayer(EachPlayer)`); shipped multiplayer Draw | one trigger at I, II and III; draw before damage |
| Summon: Choco/Mog | Goblin Wardriver (`exclude_self` PumpAll), Ambush Paratrooper (`YouControl` PumpAll) | Saga creature 3/3; four chapters; +1/+0 |
| Summon: G.F. Ifrit | Abandon Attachments optional-discard program; Burn, Burn, Tree and Fern `AddMana` | Saga creature 3/2; two paired chapter triggers; no target |

## Canaries and tests

- Simplest canary: **Year of Hell** — three-player game; each chapter makes every player draw one
  and take 2; life totals 18 → 16 → 14; sacrifice after III.
- Hardest canary: **Summon: G.F. Ifrit** — chapter I accepts the optional discard and draws, chapter
  II declines both, chapters III and IV each add one red through the stack.
- `scenario q155_batch_b::q155_saga_repeated_canary_simplest_year_of_hell_draws_and_damages_every_player`
- `scenario q155_batch_b::q155_saga_repeated_canary_hardest_summon_g_f_ifrit_optional_discard_and_repeated_red`
- `scenario q155_batch_b::q155_saga_repeated_summon_choco_mog_pumps_other_creatures_only`
- `mechanic_registry::q155_batch_b::q155_repeated_saga_identity_matches_the_pinned_bulk`
- `mechanic_registry::q155_batch_b::q155_year_of_hell_repeats_draw_and_damage`
- `mechanic_registry::q155_batch_b::q155_summon_choco_mog_pumps_other_creatures`
- `mechanic_registry::q155_batch_b::q155_summon_g_f_ifrit_repeats_optional_loot_and_red_mana`
- `mechanic_registry::q155_batch_b::q155_repeated_saga_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the two simplest canaries with all six batch-2 definitions absent:
  `evidence/batch2/q155-b2-red-year-of-hell.log` (missing card at
  `move_ready_to_battlefield`) and `q155-b2-red-binding.log` (the interaction batch).
- Final-byte green: `evidence/batch2/q155-b2-scenario-repeated.log` (3/3), plus the registry exact
  tests in `evidence/batch2/prepare-batch/` (16/16 across both families).
- Preparation batch `prepare-card-batch-6e60af81-509d-41b8-b83a-eba9b177aa01`: formatting,
  canonical IDs, conformance, all 16 exact tests, authoring lint and the six-map batch PASS.
- Metadata Refresh `card-data-3f40ff1c-821f-4cdf-8d68-5f45d90a73e3` added six fingerprint rows and
  six checklist flips (implemented 6,708 → 6,714); no unrelated drift.
- `q155-b2-all-target-clippy.log`, `q155-b2-map-evidence.log`, `q155-b2-canonical-ids.log`,
  `q155-b2-card-conformance.log`, `q155-b2-authoring-lint.log`, `q155-b2-diff-check.log`.

## MTG applicability

Current Comprehensive Rules (November 6, 2026): CR 715.1a (Saga creatures), 715.2b/715.2c (chapter
abilities and repeated chapter symbols), 715.3a/715.3c (lore entry and precombat-main action),
715.4 (sacrifice after the final chapter), 120.3 (damage), 121.1 (draw), 701.8 (discard), 106.3/106.4
(mana), 613.4c (layer-7c pump). All three are Commander-legal normal single-face Sagas.

## Review and gate

Round 1 independent review of frozen bundle `review-bundle-q155-02-saga-repeated-chapters`
(SHA-256 `3191362b31f47504e567c5ed83dafceea2686cbb675bb9ad2a61387e4d869c42`): **approved for
reviewed semantics**, no blocking defect. Evidence nits accepted and fixed without changing any
card definition: removed the stale DRAFT header, added a chapter-I self 3/3 check for Choco/Mog,
and added hand/library-size checks to Ifrit's declined discard branch. The map's program-primitive
completeness nit is recorded as accepted because the map validator does not require exhaustiveness
and both program leaves are covered by the scenario.

Final post-correction bundle: `review-bundle-q155-02-saga-repeated-chapters-final`, SHA-256
`79a3103cd917e57ecbb81124e1906cba9465b25a08533ed2e8a6376907b2f6e2`.

Batch final gate `verify-89d17bae-5562-4269-979b-e7bdf8abb43a` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,681 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `14a2e3852`;
`origin/card-campaign` matched `14a2e38522361563593d573c1c91ea6d94ab7e14` after the push.
