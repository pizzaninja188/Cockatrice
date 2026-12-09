# queue-v110 family 02 — flashback sorceries

Four sorceries whose shared typed entry is the printed flashback alternative cost, each with exactly one
shipped spell payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-flashback-sorceries |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v110/` |
| Batch | queue-v110, one consolidated gate covering families 01–03 (11 cards) |
| Status | **verified** — delta review (round 2) approved, batch gate exit 0, pushed on `card-campaign` |

## Cards

| Card | Oracle ID | Cost | Type | Flashback | Payload |
|---|---|---|---|---|---|
| Abandon the Post | `5404c6a5-399d-4237-b03c-41b6a1b79050` | `{1}{R}` | Sorcery | `{3}{R}` | Up to two target creatures can't block |
| Nightbird's Clutches | `d12b875c-0056-4a57-a7ff-09c73d00f8cc` | `{1}{R}` | Sorcery | `{3}{R}` | Up to two target creatures can't block |
| Scour All Possibilities | `3fb9f0d9-6514-4005-b65a-7929f7c4df06` | `{1}{U}` | Sorcery | `{4}{U}` | Scry 2, then draw a card |
| Shattered Perception | `9853d789-b048-4cba-a64d-db2694ca9173` | `{2}{R}` | Sorcery | `{5}{R}` | Discard your hand, then draw that many |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v110/families/02-flashback-sorceries/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 6 / 6 / 6**.
The three six-ruling lists are the same six 2021-03-19 flashback comments, each dispositioned in its
RON: exile-after-leaving as exercised (with the countered/other-exit branches on the same engine path,
not separately staged), the direct-graveyard cast as exercised by the injected-graveyard leg, the
alternative-cost definition as exercised, the printed-mana-value rule as exercised by reading the stack
spell's mana value, and the sorcery-timing restriction as exercised by the off-turn rejection.

## The stable typed shape

`flashback_cost: Some("<printed cost>")` plus exactly one shipped spell payload:

- Abandon the Post / Nightbird's Clutches:
  `ApplyCombatRestriction(scope: Chosen((kind: Creature)), restriction: (cant_block: true))` with a
  `min: 0, max: 2` target group — Bellowing Bruiser // Beat a Path's exact shape.
- Scour All Possibilities: `spell_program` with `Perform(Scry(count: 2))` then `Perform(Draw(count: 1))` —
  Deliberate / Preordain's shape.
- Shattered Perception: Tolarian Winds' `Discard(quantity: All)` then
  `Draw(count: Count(CardsMatchingResult(...)))` program.

The two restriction cards print the same line but are distinct Oracle identities; keeping both is
deliberate, and the registry test asserts the two-identical/one-scry/one-exchange distribution.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Abandon the Post | Bellowing Bruiser // Beat a Path (two-target restriction) + Firebolt / Silent Departure (flashback) | Sorcery frame, `{3}{R}` flashback | `…cast_from_hand_at_the_exact_printed_cost`, `…flash_back_pay_the_alternative_cost_and_exile`, `…sorcery_timing_still_applies_to_flashback`, `…restriction_payloads_apply_to_each_chosen_creature`, `…restriction_rejects_a_noncreature_target`, `…restriction_keeps_the_remaining_target_when_one_leaves`, `…restriction_expires_at_cleanup` |
| Nightbird's Clutches | Same restriction + same flashback shape | Sorcery frame, `{3}{R}` flashback | Same scenarios (parameterized over both restriction cards) |
| Scour All Possibilities | Deliberate / Preordain (scry two, draw one) + Silent Departure (`{4}{U}` flashback) | Sorcery frame | The three flashback legs plus `…scry_payload_looks_at_two_and_draws_the_next` |
| Shattered Perception | Tolarian Winds (discard all, draw that many) + Bump in the Night (`{5}{R}` flashback) | Sorcery frame | The three flashback legs plus `…hand_exchange_discards_every_card_then_draws_that_many` (two hand sizes) |

Reused evidence: the flashback cast path is the shipped q73/q18 family; the restriction, scry and
discard-draw payloads each have shipped primitives. This family adds the combination on these cards and
the exact-count/target/stale-path assertions.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The countered and
other-exit flashback branches are not separately staged because they share the one exile path.

## Canaries and ordering

- Simplest: **Abandon the Post** — one restriction instruction and no Program.
- Hardest: **Shattered Perception** — a linked discard/draw Program with a printed mana value of 3 and a
  flashback cost of `{5}{R}`.

## Intended red, then green

- **Red on the final frozen bytes** with all eleven RONs absent: see the family-01 evidence directory —
  **34 of 34** queue-v110 tests failed, **0 vacuous passes**.
- **Green on the same bytes:** `.../evidence/green-core-final2-bytes.log` (24 scenarios) and
  `.../green-registry-final2-bytes.log` (10 registry tests).

## Probes run

| Probe | Observed red |
|---|---|
| Nightbird's Clutches `spell_effect` emptied | all four restriction scenarios fail |
| Shattered Perception `Discard(quantity: All) → Exact(2)` | the hand-exchange counts fail |

## Review

- Round 1 returned six changes required, all evidence defects: the Shattered Perception flashback leg
  could deck the player; Nightbird's restriction was never behaviourally tested; target legality was
  unproven; the stack mana value was only asserted in prose and the Shattered Perception comment said 2
  instead of 3; the direct-graveyard ruling was overclaimed; and the graveyard-priority ruling was
  marked N/A with a false reason.
- All six were fixed with real behavioural evidence: direct-graveyard injection, stack mana value read
  from the engine, creature-only target scope, a noncreature rejection, a two-target stale case, real
  block-offer coverage for both cards with a positive control, zero-target no-restriction coverage, and
  corrected dispositions.
- Round 2 (delta) **approved**. Remaining items were accepted evidence-only nits and were applied
  without another round: binding the creature filter in the registry test, explicit no-loss and mana-pool
  assertions, corrected map paths and `covers` text, and reworded dispositions.

## Tests

- `tricerules-core/tests/scenario/q110_batch_b.rs` — nine scenarios covering all four members.
- `tricerules-cards/tests/q110_batch_b.rs` — four registry tests, including the pinned fingerprint
  guard. Registered in `tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Abandon the Post | 1, 2 | `/faces/0/spell_effect/0`, `/faces/0/flashback_cost` |
| Nightbird's Clutches | 1, 2 | `/faces/0/spell_effect/0`, `/faces/0/flashback_cost` |
| Scour All Possibilities | 1, 2 | `/faces/0/spell_program/body/steps/0`, `/…/steps/1`, `/faces/0/flashback_cost` |
| Shattered Perception | 1, 2 | `/faces/0/spell_program/body/steps/0`, `/…/steps/1`, `/faces/0/flashback_cost` |

No `Fallback` and no fragment selector. Physical spells carry no face-level mapping, matching the
shipped flashback cards.

## Fingerprints

Added by the single queue-v110 refresh: 11 fingerprint rows and 11 checklist flips, no unrelated drift.

## Batch gate

Shared with families 01 and 03 in the one consolidated queue-v110 gate.
