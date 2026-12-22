# q155-01-saga-token-compositions (4 cards)

## Selection

Queue-v155 cohort, 4 cards. The v154 strict normal-layout and alternate-layout scans matched raw
Oracle lines; Saga chapter lines begin with presentation markers (`I — `, `I, II — `) and were
therefore never admitted. This queue re-scanned unimplemented Commander-legal Sagas by chapter
effect and selected a coherent three-chapter token cohort whose every chapter maps to an existing
typed instruction with a shipped analogue. Revalidated by Oracle ID and printed name against the
pinned bulk, live registry, maps, `CARDS.md`, `queue-exclusions.txt` and `blocked.tsv`; see
`build/campaign/queue-v155/revalidation.tsv` and `cards.tsv`.

Stable typed shape: `Enchantment — Saga` with only `SagaChapter` triggered abilities, three
chapters, at least one `CreateTokens` chapter, and every chapter composed of one or more existing
typed instructions. All four enter normally (no read ahead) and use the registry-materialized lore
entry replacement and sacrifice-after-final-chapter state-based action.

## Exact cards

| Oracle ID | Card | Mana | Type line | Oracle text |
|---|---|---|---|---|
| c15bb7eb-aaaa-4468-9641-8f706d6137e8 | History of Benalia | {1}{W}{W} | Enchantment — Saga | I, II — Create a 2/2 white Knight creature token with vigilance. III — Knights you control get +2/+1 until end of turn. |
| 1ae54fe7-b1d3-4c13-a8ef-f502cf3eb1a0 | The Birth of Meletis | {1}{W} | Enchantment — Saga | I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. II — Create a 0/4 colorless Wall artifact creature token with defender. III — You gain 2 life. |
| 228fe7f0-54ad-411b-bedb-65a1bc2a099b | Oath of the Grey Host | {3}{B} | Enchantment — Saga | I — You and target opponent each create a Food token. II — Each opponent loses 3 life. Create a Treasure token. III — Create three tapped 1/1 white Spirit creature tokens with flying. |
| 7398c8b2-373a-41c7-ac6c-7329f5944462 | Origin of the Hulk | {2}{G} | Enchantment — Saga | I — Create a 1/1 green and white Citizen creature token. II — Put two +1/+1 counters on target creature you control. III — Target creature you control gets +3/+3 and gains trample until end of turn. |

All four are normal-layout, single-face Sagas and Commander-legal. Exact source and rulings:
`source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v155/families/q155-01-saga-token-compositions/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

Rulings disposition: History of Benalia's 2018-04-27 ruling fixes the final chapter to the Knights
controlled when it resolves; the scenario asserts a non-Knight and an opponent's Knight are
unaffected. The other rulings are the generic Saga lore/chapter/sacrifice rules (CR 715) or, for
Oath, generic Food rules; none changes a printed effect.

## The stable typed shape

1. `types: ["Enchantment", "Saga"]`; no spell effect, activated ability or authored static ability.
   The registry materializes the intrinsic "enters with a lore counter" replacement
   (`intrinsic_saga_lore`).
2. Every printed chapter is one `SagaChapter` trigger. A combined chapter symbol (`I, II`) is one
   trigger with `chapters: [1, 2]` (CR 715.2c).
3. History of Benalia: two chapters create the shipped `knight_w_2_2_vigilance` token; chapter III
   is `PumpAll` filtered to controller `YouControl` and subtype `Knight` (+2/+1).
4. The Birth of Meletis: chapter I is `SearchLibrary` with `card_type: BasicLand` and
   `required_subtypes: ["Plains"]`, `reveal: true`, default hand destination and shuffle; chapter II
   creates the new `wall_c_0_4_defender` token; chapter III is `GainLife(2)`.
5. Oath of the Grey Host: chapter I is two `CreateTokens(food)` instructions, the second with
   `who: TargetedPlayer(group_index: 0, kind: OpponentPlayer)` (Ashling's Command / Brigid's Command
   shape); chapter II is `LoseLife(3, EachOpponent)` plus one Treasure; chapter III creates three
   tapped `spirit_w_1_1_flying` tokens.
6. Origin of the Hulk: chapter I creates the new `citizen_gw_1_1` token; chapter II is
   `PutCounters(PlusOnePlusOne, 2)` on a creature you control; chapter III is `PumpTarget(+3/+3)` plus
   `GrantKeywords([Trample])` on one creature you control.

The two new tokens are data definitions, not new rules contracts:

- `wall_c_0_4_defender` — colorless 0/4 Artifact Creature — Wall with defender.
- `citizen_gw_1_1` — green and white 1/1 Creature — Citizen.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| History of Benalia | Call the Cavalry's token; Call to Glory's subtype-scoped `PumpAll` | combined I/II trigger; Knight filter instead of Samurai; +2/+1 instead of +1/+1 |
| The Birth of Meletis | Lay of the Land's basic-land hand search; shipped artifact-creature tokens | basic Plains predicate; new 0/4 Wall token; two life instead of a card |
| Oath of the Grey Host | Ashling's Command / Brigid's Command targeted token recipient; shipped Food/Treasure/Spirit tokens | three chapters; two Food recipients; each-opponent drain and one Treasure; three tapped Spirits |
| Origin of the Hulk | shipped `PutCounters`; Aerial Boost's pump-plus-keyword pair | new Citizen token; two counters; +3/+3 and trample |

## Canaries and tests

- Simplest canary: **The Birth of Meletis** — basic-Plains-only search, private choice and shuffle,
  one 0/4 colorless artifact Wall with defender, exactly 2 life, sacrifice after III.
- Hardest canary: **Oath of the Grey Host** — three-player game; self is not a legal opponent;
  only the chosen opponent and the controller get Food; each opponent loses 3 while the controller
  does not; one Treasure; exactly three tapped 1/1 white flying Spirits.
- `scenario q155_batch_a::q155_saga_canary_simplest_birth_of_meletis_tutors_wall_and_gains_two`
- `scenario q155_batch_a::q155_saga_canary_hardest_oath_of_the_grey_host_scopes_target_and_each_opponent`
- `scenario q155_batch_a::q155_saga_history_of_benalia_makes_two_knights_then_pumps_only_knights`
- `scenario q155_batch_a::q155_saga_history_of_benalia_does_not_pump_a_later_knight`
- `scenario q155_batch_a::q155_saga_origin_of_the_hulk_makes_a_citizen_and_pumps_one_creature`
- `scenario q155_batch_a::q155_saga_birth_of_meletis_fails_to_find_without_a_basic_plains`
- `mechanic_registry::q155_batch_a::q155_saga_identity_matches_the_pinned_bulk`
- `mechanic_registry::q155_batch_a::q155_history_of_benalia_has_the_printed_knights_and_pump`
- `mechanic_registry::q155_batch_a::q155_birth_of_meletis_has_the_printed_search_wall_and_life`
- `mechanic_registry::q155_batch_a::q155_oath_of_the_grey_host_has_the_printed_token_and_drain_chapters`
- `mechanic_registry::q155_batch_a::q155_origin_of_the_hulk_has_the_printed_token_counters_and_pump`
- `mechanic_registry::q155_batch_a::q155_saga_tokens_match_the_printed_bodies`
- `mechanic_registry::q155_batch_a::q155_saga_fingerprints_match_the_pinned_oracle_text`

## Focused evidence

- Intentional red on the final test bytes with all four definitions absent:
  `evidence/q155-red-scenario-final.log` — the simplest canary fails at
  `move_ready_to_battlefield` because `the_birth_of_meletis` is not in the registry.
- Final-byte focused green: `evidence/q155-green-scenario-simplest.log` (1/1),
  `q155-green-scenario-hardest.log` (1/1), `q155-scenario-family-green.log` (6/6),
  `q155-registry-family-green.log` (7/7).
- Preparation batch `prepare-card-batch-8badef73-4510-4cd4-8f44-53e35612f52a`: formatting,
  canonical IDs, card conformance, all 12 exact focused tests, authoring lint and the four-map
  review-map batch PASS; logs under `evidence/prepare-batch/`.
- Metadata Refresh batch `card-data-0fb5a5f5-8af7-4e78-8e21-ce5951503736` added exactly four
  fingerprint rows and four checklist flips (implemented count 6,704 → 6,708); no unrelated drift.
  The later preparation refresh `card-data-71e9d788-4f6b-4ac5-a6f0-628fa2db88ed` was a no-op.
- `evidence/q155-canonical-ids.log`, `q155-card-conformance.log`, `q155-authoring-lint.log`,
  `q155-map-evidence.log`, `q155-metadata-refresh.log`, `q155-diff-check.log`.

## MTG applicability

Current Comprehensive Rules (November 6, 2026): CR 715.2b (chapter abilities trigger when the lore
count that was below N becomes at least N), 715.2c (combined chapter symbols), 715.3a (a Saga
without read ahead enters with a lore counter), 715.3c (precombat-main lore action) and 715.4
(sacrifice after the final chapter ability leaves the stack). Also CR 111.1/111.2 (tokens and
creating player ownership), 119.3 (life loss), 122.1 (counters), 701.20/701.23/701.24 (reveal,
search, shuffle), 702.3 (defender), 702.19 (trample) and 613.4c (layer-7c pump). All four cards are
Commander-legal, normal-layout single-face Sagas.

## Review and gate

Round 1 used two independent read-only reviewers on frozen bundle
`review-bundle-q155-01-saga-token-compositions` (SHA-256
`ac968254040bf2076c95f31bed38fdfad6c84e9aee30153761e94b31548db960`). Both found the card and token
definitions semantically correct; neither found a blocking rules defect. The first approved the
reviewed semantics and asked for final-bytes red evidence and the missing diff-check log. The
second independently confirmed the six definitions and requested evidence-only coverage: a
History later-Knight test, a Birth reveal assertion, a Birth failed-search continuation, an
Origin chapter-III target restriction, and the Origin `PumpTarget`/`GrantKeywords` controller
assertions.

Accepted evidence corrections, with no card-definition or expectation change: reran the canary red
on the final bytes with all four definitions absent; added the History later-Knight test; added the
Birth `CardsRevealed` assertion and extended the failed-search test through chapters II and III;
added the Origin chapter-III opponent-target rejection; added the registry controller assertions;
regenerated `q155-diff-check.log`; corrected the metadata-refresh attribution. The delivered
Citizen token keeps `colors: [Green, White]` (the printed order; colors are unordered) and no
further review is requested for these evidence-only corrections.

Final post-correction bundle: `review-bundle-q155-01-saga-token-compositions-final`, SHA-256
`8f77c200f90fe41d875f66457dde24e4e124b69a01eae02e255449058571c2f1`.

Batch final gate `verify-f5ff5cb2-7c06-4a74-8bdf-5b2b4b595d8c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree: **13,665 passed / 0 failed / 1
ignored across 21 suites**. The gate included CardData, the dependency boundary, every package
format check, all-target Clippy and the full Rust suite. Product commit `1efde1bff`;
`origin/card-campaign` matched `1efde1bff7756ee310e9628e40acf3d68de54103` after the push.
