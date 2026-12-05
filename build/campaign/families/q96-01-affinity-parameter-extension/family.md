# queue-v96 family 01 — affinity parameter extension

Eight cards, one typed shape, eight distinct authored parameter values.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-affinity-parameter-extension |
| Cards | 8 |
| Band | parameter (mechanics fit 8; the remaining authorable population) |
| Status | awaiting independent review, then the batch gate |
| Queue | `build/campaign/queue-v96/` |

## Cards

| Card | Oracle ID | Cost | Affinity counts | Printed keyword | Body |
|---|---|---|---|---|---|
| Spire Golem | `bfdc6bbc-7402-40ae-91be-658afca2f145` | `{6}` | Island subtype | Flying | 2/4 |
| Angelic Observer | `17df0fda-d726-4c9d-bf44-6f2e3a347117` | `{5}{W}` | Citizen creature subtype | Flying | 3/3 |
| Sky-Blessed Samurai | `dad767d4-e7d4-4fe0-8a18-bb434c5268eb` | `{6}{W}` | Enchantment permanent type | Flying | 4/4 |
| Argivian Phalanx | `1ca8d2cb-58ba-476b-a4f2-1bf273a54cf3` | `{5}{W}` | Creature (unfiltered) | Vigilance | 4/4 |
| Oxidda Finisher | `f308a1de-94a6-4f9f-8f46-6f2018959b40` | `{5}{R}{R}` | Equipment subtype | Trample | 7/5 |
| Hellspur Brute | `81e5c62c-5aed-41e2-8bd1-610022e880bd` | `{4}{R}` | Outlaw five-branch OR | Trample | 5/4 |
| Leonardo, Worldly Warrior | `94dcbcc0-6941-4e8c-8741-4b47ae231eba` | `{7}{W}` | Creature (unfiltered) | Double strike | 5/5 |
| Ethersworn Sphinx | `71366469-04ea-4526-bf24-7abc02fdc5ab` | `{7}{W}{U}` | Artifact permanent type | Flying + cascade | 4/4 |

## Source and rulings

Exact pinned source JSON and rulings per card are under
`build/campaign/queue-v96/families/01-affinity-parameter-extension/{source,rulings}/`, joined by Oracle
ID from the pinned bulk (`a9a2fd3b…`) and pinned rulings (`84f4c793…`), both asserted by `prepare.py`.

Ruling counts: Ethersworn Sphinx 12, Hellspur Brute 3, Argivian Phalanx 2, Leonardo 2, and none for
Spire Golem, Angelic Observer, Sky-Blessed Samurai or Oxidda Finisher.

**The four blocks that constrain the engine path**, each exercised rather than restated as prose:

- *Affinity reduces only generic* (Ethersworn Sphinx 2021-06-18; Argivian Phalanx 2022-09-09) —
  `q96_affinity_canary_hardest_*` pays `{W}{U}` pips plus five generic for a nine-mana-value spell, and
  the shared floor test proves the colored pips alone remain payable when the generic floors at zero.
- *Mana value comes from the mana cost only* (Ethersworn Sphinx 2021-06-18; Argivian Phalanx
  2022-09-09; Leonardo 2026-01-27) — the Ethersworn Sphinx canary reads the **stack spell's** derived
  `mana_value` (9), not the amount paid. That is the falsifiable form: an engine that folded the
  reduction into the mana value fails here while still passing the pool assertion. It is the family's
  single mana-value witness; Argivian Phalanx and Leonardo are covered for the *reduction* by the
  shared scenarios and for the *invariant* by that same canary.
- *Outlaw is not a creature type* (Hellspur Brute 2024-04-12) —
  `q96_affinity_outlaw_counter_*` proves a five-outlaw-subtype changeling counts **once**, and the
  registry test asserts no branch names `Outlaw`.
- *The reduction is fixed before payment* (Ethersworn Sphinx) and *increases precede reductions*
  (Leonardo) — N/A: no family member has a cost increase, and this engine determines and commits the
  total cost in one transaction, so no player can act between announcement and payment.

## Copy-from definitions

- Cost modifier: `brine_giant.ron` (enchantment permanent type) and `tangle_golem.ron` (subtype
  predicate). Both are q95 deliveries; this family changes only the `matching` predicate.
- Outlaw disjunction: `take_the_fall.ron` and `mine_raider.ron` author the identical five-branch
  `any_of`, and `rakish_crew.ron` uses `any_subtypes` for the same list.
- Cascade: `enlisted_wurm.ron`, `kathari_remnant.ron`, `shardless_agent.ron`,
  `maelstrom_colossus.ron` all carry `spell_keywords: [Cascade]`.

## Differences from the analogue

1. **`kind: Creature` as a counting predicate has one shipped precedent.**
   `salt_road_packbeast.ron` already uses it for affinity-for-creatures, so this is reuse of an
   established shape rather than a new one; `issue_112_spell_cost_reductions.rs` covers it
   behaviourally. Argivian Phalanx and Leonardo differ from that analogue only in cost, body and
   rider, and `q96_affinity_creature_counter_*` plus the strengthened shared scenario prove an
   artifact, a land and a creature are distinguished correctly.
2. **`required_subtypes: ["Citizen"]` and `["Equipment"]`** are the first *creature* and *artifact*
   subtype counting classes. The matcher is the same `has_type` predicate, so no engine change is
   implied — but the scenario proves a noncreature artifact does not satisfy `Equipment` (against Myr
   Enforcer) and that citizens count.
3. **Ethersworn Sphinx is the first affinity card with `spell_keywords: [Cascade]`.** The two entries
   are independent: the cost modifier is a cast-time replacement, cascade is a cast trigger. The
   canary asserts both (mana value 9 *and* a cascade item on the stack). Cascade's own resolution is
   already executed by `deck_coverage_wildsear.rs`, including the face-up exile, the bottom-in-random-
   order and the decline path, so no new harness was needed.
4. **Leonardo has four subtypes plus Legendary.** `supertypes: ["Legendary"]` and
   `types: ["Creature", "Mutant", "Ninja", "Turtle"]`; the registry test asserts the full ordered list.

## Test evidence

Both canaries and seven shared scenarios, in `tricerules-core/tests/scenario/q96_batch_a.rs`:

| Test | What it proves |
|---|---|
| `q96_affinity_canary_simplest_spire_golem_is_a_printed_cost_artifact_flyer` | canary: no Islands → no reduction, `{6}` is paid exactly, 2/4 flyer resolves |
| `q96_affinity_canary_hardest_ethersworn_sphinx_…` | canary: two artifacts reduce 2, both pips paid, stack mana value 9, cascade fires |
| `q96_affinity_cards_count_only_their_own_class_you_control` | each card counts only its own class; two instances of every decoy class (widened and displaced) must not count |
| `q96_affinity_cards_ignore_opponents_permanents` | five matching permanents on the opponent side reduce nothing, and the full cost is then required |
| `q96_affinity_cards_floor_at_zero_and_keep_every_colored_pip` | over-counting floors at zero, colored pips stay payable |
| `q96_affinity_creature_counter_counts_every_creature_you_control` | `kind: Creature` counts creatures only |
| `q96_affinity_outlaw_counter_counts_each_outlaw_once_and_never_a_non_outlaw` | outlaw OR semantics, changeling counts once |
| `q96_affinity_equipment_counter_ignores_creature_artifacts` | Equipment predicate excludes plain artifact creatures |
| `q96_affinity_cards_leave_opponent_hidden_zones_and_life_untouched` | privacy and life scope |

Registry conformance in `tricerules-cards/tests/q96_batch_a.rs`:
`q96_affinity_cards_map_definitions_and_their_one_cost_modifier`,
`q96_affinity_cards_keep_every_colored_pip_above_the_reducible_generic`,
`q96_affinity_cards_author_the_exact_printed_counting_predicate` (the literal predicate per card,
against the printed affinity class),
`q96_batch_fingerprints_match_the_pinned_oracle_text`.

The shared scenario's decoys were strengthened after round-1 review. Each card now faces decoys
chosen to trap the two realistic slips: a *widened* predicate (a creature for a subtype count,
a plain artifact for Equipment, any permanent for a creature count) and a *displaced* one (a
different subtype or card type). Both mutations were proven to fail: changing Angelic Observer's
`["Citizen"]` to `[]` reports 6 instead of 2, and changing Ethersworn Sphinx's `[Artifact]` to
`["Equipment"]` reports 2 instead of 4.

### Deliberate reds

- Simplest: removing `spire_golem.ron` makes the canary fail with
  `missing cast action for spire_golem`. Recorded, then the file was restored.
- Hardest: removing `ethersworn_sphinx.ron` makes the hardest canary fail with
  `missing cast action for ethersworn_sphinx`. Recorded, then restored.
- One real defect the red surfaced: `q96_affinity_cards_count_only_their_own_class_you_control`
  initially used a non-outlaw as Hellspur Brute's counting class, which failed with
  `left: 0, right: 2`. That was a test-table error, fixed to `eyeblight_assassin` (an Elf Assassin).

## Acceptance

Focused green after each coherent increment:

```
cd tricerules && cargo test --quiet -p tricerules-core --test scenario q96_affinity
cd tricerules && cargo test --quiet -p tricerules-cards --test mechanic_registry q96
```

Formatting and lint clean: `cargo fmt --all -- --check`, and `cargo clippy -p tricerules-cards
-p tricerules-core --tests -- -D warnings`.

`scripts/check-card-evidence.ps1 -Preparation` passes all 3635 direct-RON review maps, including the
eight added here.

## Metadata

`scripts/update-card-data.ps1 -Mode Refresh` ran once, producing exactly 15 new fingerprint rows (the
eight here plus seven from families 02 and 03) and exactly 15 `CARDS.md` flips, with no unrelated
drift.

## MTG rules surface area

Substantive. CR 702.41a (affinity), 601.2f (cost determination), 202.3 (mana value), 118.7 (a cost
cannot go below zero), 702.9a-b (flying), 702.19 (trample), 702.20 (vigilance), 702.4 (double strike),
702.85a-c (cascade), 105.2 (color) and 205.3 (creature types, for the outlaw list). Each cited clause
is named in the card file comments against the specific assertion that exercises it.
