# queue-v96 family 02 — Changeling plus one keyword

Four creatures whose entire printed text is the Changeling characteristic-defining ability on line 1
and one static keyword on line 2.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-changeling-keyword |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Status | awaiting independent review, then the batch gate |
| Queue | `build/campaign/queue-v96/` |

## Cards

| Card | Oracle ID | Cost | Keyword | Body |
|---|---|---|---|---|
| Avian Changeling | `767c1f97-03de-474d-9112-e7521ba3b3f3` | `{2}{W}` | Flying | 2/2 |
| Changeling Sentinel | `2977aae2-225d-4f3f-8bf7-535f542a7391` | `{3}{W}` | Vigilance | 3/2 |
| Game-Trail Changeling | `384611fb-aca2-4e2d-9125-44ea034de08b` | `{3}{G}{G}` | Trample | 4/4 |
| Venomous Changeling | `f1929f1f-6aa3-4308-bbff-cab03883ac68` | `{2}{B}` | Deathtouch | 1/3 |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v96/families/02-changeling-keyword/source/`,
joined by Oracle ID. **No pinned rulings for any of the four**, which is why the CR citations carry
the whole semantic burden.

## The composition, and why it is not one clause

`Changeling` is a **characteristic-defining ability**, not a `Keyword`:

- `CharacteristicDefiningAbility::Changeling` sets `all_creature_types` on the characteristics
  snapshot (`tricerules-core/src/engine/characteristics.rs:400-408` and `:776-784` for the
  copiable-values path).
- `Characteristics::has_type` consults that flag (`characteristics.rs:65-68`), so subtype predicates
  match in every zone.
- `issue_154_changeling.rs` and `deck_coverage_duplicant.rs` already assert the flag through copy and
  type-change effects.

`Keyword` has no `Changeling` variant, so writing it into `keywords` is not even representable — the
data fails to parse. The guard is therefore two-sided: the map points at
`/faces/0/characteristic_defining_abilities/0`, and
`q96_changeling_cards_map_the_cda_and_their_one_keyword` asserts the definition is
`CharacteristicDefiningAbility::Changeling` rather than a keyword.

The printed keyword on line 2 is independent: a card with only the CDA would satisfy every subtype
filter but print no keyword, and a card with only the keyword would have the keyword without the type
identity. Both are asserted per card.

## Copy-from definitions

`gangly_stompling.ron` (Changeling CDA + Trample) and `chitinous_graspling.ron` (Changeling CDA +
Reach) are byte-for-byte this shape. `skeletal_changeling.ron` and `ghostly_changeling.ron` are the
same CDA with an activated ability instead of a static keyword. All four are shipped and reviewed.

## Differences from the analogue

Only the keyword and the body differ from Gangly Stompling. No new primitive, no new parameter value,
no shared-test change. The family exists because the four keywords span four different rules areas
(evasion, attack-tap, combat damage assignment, damage lethality), so a single shared keyword
assertion would not cover them.

## Test evidence

`tricerules-core/tests/scenario/q96_batch_a.rs`:

| Test | What it proves |
|---|---|
| `q96_changeling_canary_simplest_avian_changeling_is_every_creature_type_and_flies` | canary: exact cost, 2/2, flying, `all_creature_types`, an unprinted subtype present, the printed type line unchanged |
| `q96_changeling_canary_hardest_sentinel_keeps_vigilance_and_the_type_identity` | canary: 3/2 with vigilance and **not** flying, all creature types, a subtype it does not name |
| `q96_changeling_cards_are_every_creature_type_and_keep_their_one_keyword` | per card: body, its keyword, the other three absent, sample unprinted subtypes, and **not** Artifact/Land/Instant |
| `q96_changeling_cards_are_illegal_targets_for_a_non_elf_removal_spell` | the sharpest observable: Eyeblight's Ending ("target creature that isn't an Elf") resolves against a Bear but is **rejected at cast** against the changeling |
| `q96_changeling_cards_leave_opponents_untouched` | privacy and scope |

The target-legality test is deliberately a two-case execution rather than a characteristics read: the
control case proves the spell itself works, so the changeling rejection cannot pass by the spell being
broken.

Registry conformance in `tricerules-cards/tests/q96_batch_a.rs`:
`q96_changeling_cards_map_the_cda_and_their_one_keyword`,
`q96_changeling_cards_present_the_changeling_line_exactly_once`,
`q96_batch_fingerprints_match_the_pinned_oracle_text`.

### Deliberate red

Removing `avian_changeling.ron` makes the simplest canary fail with
`cast Avian Changeling: MissingCard("avian_changeling")`. Recorded, then restored.

One real defect the first run surfaced: the target-legality assertion was originally a tautology — it
called `inject_card_into_hand` and then asserted a `characteristics.has_type("Elf")` that the CDA had
already established, so it proved nothing about the *matcher*. It was replaced with the actual-cast
rejection above. This is exactly the class of defect the review contract asks about ("a plausible but
incomplete sentence is worse than an identified fallback").

## Acceptance

```
cd tricerules && cargo test --quiet -p tricerules-core --test scenario q96_changeling
cd tricerules && cargo test --quiet -p tricerules-cards --test mechanic_registry q96
```

Formatting and clippy clean. `check-card-evidence.ps1 -Preparation` passes.

## Metadata

Covered by the single 15-row refresh described in family 01. Four `CARDS.md` flips.

## MTG rules surface area

Substantive. CR 702.73a (changeling as a characteristic-defining ability), 205.3m (the creature-type
list; changeling grants creature types only, never Artifact/Land/Instant), 702.9a-b (flying), 702.20a-b
(vigilance), 702.19 (trample), 702.2 (deathtouch) and 115.1/608.2b (target legality, for the
Eyeblight's Ending test).
