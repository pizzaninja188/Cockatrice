# queue-v96 family 03 — Cycling plus printed keywords

Three creatures combining a hand-zone Cycling activated ability with printed keyword riders, across
**two distinct** cycling costs (`{2}` twice, `{U}` once).

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-cycling-keyword |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Status | awaiting independent review, then the batch gate |
| Queue | `build/campaign/queue-v96/` |

## Cards

| Card | Oracle ID | Cost | Cycling | Keywords | Body |
|---|---|---|---|---|---|
| Jungle Weaver | `a585186c-d7c2-4f8b-acdc-c5f9ab950398` | `{5}{G}{G}` | `{2}` | Reach | 5/6 |
| Shimmering Barrier | `94674840-c73c-4659-80b9-11140d1deaa3` | `{1}{W}` | `{2}` | Defender, first strike | 1/3 |
| Striped Riverwinder | `725972de-4816-44cf-a2a5-4326c3bc1b4b` | `{6}{U}` | `{U}` | Hexproof | 5/5 |

## Source and rulings

Exact pinned source JSON and rulings under
`build/campaign/queue-v96/families/03-cycling-keyword/{source,rulings}/`. Jungle Weaver and Shimmering
Barrier each carry one pinned 2008-10-01 ruling; Striped Riverwinder carries none.

**That ruling is the semantic spine of the family:**

> Cycling is an activated ability. Effects that interact with activated abilities (such as Stifle or
> Rings of Brighthearth) will interact with cycling. Effects that interact with spells (such as Remove
> Soul or Faerie Tauntings) will not.

It is what makes the hand-zone activated-ability representation correct rather than a special
"discard to draw" effect. The scenario asserts it structurally: after activating, the stack holds an
item with `ability_text: Some(..)` and `card_id == <the card>`, i.e. an ability and not a spell.

## Why the costs must not be normalized

`shape_line` in the scan tooling collapses a keyword's parameter to `_`, so a normalization-only
grouping would treat `Cycling {2}` and `Cycling {U}` as one shape. They share the *typed* shape
(hand zone, mana cost + `DiscardSelf`, `Draw(1)`) but the printed cost is a parameter and a family
that asserted only "cycling costs two" would be wrong for Striped Riverwinder.

`q96_cycling_costs_are_the_printed_parameters_not_one_normalized_value` asserts the family contains
both a generic and a non-generic cost, and every scenario row carries its own printed cost, so the
parameter cannot silently collapse.

## Copy-from definitions

`ridge_rannet.ron` and `primoc_escapee.ron` are the shipped `{2}` cycling shape; `savai_triome.ron`,
`secluded_steppe.ron` and `barren_moor.ron` carry colored cycling costs on lands. `cycling_two_batch.rs`
executes the generic shape and `cycling_keyword_batch.rs` the keyword-plus-cycling shape.

## Differences from the analogue

1. **`Cycling {U}` (Striped Riverwinder)** — a colored cycling cost on a creature. Shipped
   creatures already carry them (`desert_cerodon` at `{R}`, `lurching_rotbeast` at `{B}`), so the
   typed shape is unchanged and this is pure parameter reuse; the point is that the parameter must
   not be normalized away across the family.
2. **Shimmering Barrier combines Defender with cycling and first strike.** Three Oracle lines, two
   keywords, one activation. It is the only member where one keyword is a *restriction*; the scenario
   asserts attack illegality via `selectable_attacker_ids`, which is the engine's own legality
   predicate, not a keyword read.
3. **No new primitive**, no new parameter kind, no shared-test change.

## Test evidence

`tricerules-core/tests/scenario/q96_batch_a.rs`:

| Test | What it proves |
|---|---|
| `q96_cycling_canary_simplest_jungle_weaver_cycles_for_two_and_draws_one` | canary: `{2}` paid, self discarded, stack item is an *ability*, exactly one card drawn |
| `q96_cycling_canary_hardest_shimmering_barrier_keeps_defender_and_first_strike` | canary: 1/3, Defender and first strike, not hexproof, and — after clearing summoning sickness and reaching the declare-attackers step with a decoy legal attacker — **not in `selectable_attacker_ids`, with the declaration rejected** |
| `q96_cycling_cards_cycle_for_their_printed_cost_and_draw_one` | per card: its own printed cost, self-discard, ability-not-spell, one draw, hand size unchanged, opponent untouched |
| `q96_cycling_cards_reject_cycling_outside_the_hand` | a battlefield copy has no activatable cycling ability, and the rejected activation changes no state |
| `q96_cycling_cards_carry_their_printed_keywords_and_body` | body and every printed keyword after an actual cast |
| `q96_cycling_cards_leave_opponents_untouched` | privacy and scope |

Registry conformance in `tricerules-cards/tests/q96_batch_a.rs`:
`q96_cycling_cards_map_the_hand_zone_ability_and_their_keywords` (source zone, presentation line,
mana cost, `DiscardSelf`, `Draw(1)`), `q96_cycling_costs_are_the_printed_parameters_not_one_normalized_value`,
`q96_batch_fingerprints_match_the_pinned_oracle_text`.

### Deliberate reds

- Removing `jungle_weaver.ron` makes the simplest canary fail at engine construction with
  `MissingCard("jungle_weaver")`. Recorded, then restored.
- The attack-legality assertion was itself proven falsifiable without touching the card: it now
  asserts a decoy `grizzly_bears` **is** selectable in the same batch, so the vector is known to be
  live, and the Barrier is known to be absent. (Removing `Defender` from the card fails earlier, at
  the `effective_has_keyword` assertion, so it is not the right probe for the attack path.)
- The first draft asserted `e.state.stack.is_empty()` after activating cycling. That **failed**, and
  it was the test that was wrong: CR 602.2a puts an activated ability on the stack, it simply is not a
  spell. The assertion was corrected to check `ability_text.is_some()` — the distinction the pinned
  ruling actually turns on. This is a genuine improvement over the naive form, which would have
  passed for a broken implementation that resolved cycling without using the stack at all.

## Acceptance

```
cd tricerules && cargo test --quiet -p tricerules-core --test scenario q96_cycling
cd tricerules && cargo test --quiet -p tricerules-cards --test mechanic_registry q96
```

Formatting and clippy clean. `check-card-evidence.ps1 -Preparation` passes.

## Metadata

Covered by the single 15-row refresh described in family 01. Three `CARDS.md` flips.

## MTG rules surface area

Substantive. CR 702.29a-b (cycling), 602.2a (an activated ability goes on the stack but is not a
spell), 702.17 (reach), 702.3 (defender), 702.7 (first strike) and 702.11a-b (hexproof).
