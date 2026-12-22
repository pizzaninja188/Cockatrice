# queue-v118 family 02 — two-mode commands

Six modal spells whose shared typed entry is `modal_spell` with exactly two one-line modes, each
one shipped typed effect. This is the wider `choose one -` remainder after the delivered
`q117-01-two-mode-commands` family.

## Delivery summary

| Item | Value |
|---|---|
| Family | q118-02-two-mode-commands |
| Cards | 6 |
| Band | simple single-primitive cohort (3–10): one `modal_spell` entry per card |
| Queue | `build/campaign/queue-v118/` |
| Batch | queue-v118, one consolidated gate covering families 01–03 (18 cards) |
| Status | **verified** — review approved; batch gate `verify-3ea1d11a-8845-44e0-85da-7bfb0fb6b3d7` exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Modes |
|---|---|---|---|---|
| Auntie's Sentence | `406e6db7-6e31-44b9-a793-57ee10688f71` | `{1}{B}` | Sorcery | controller chooses an opponent's revealed nonland permanent, that player discards it; target creature gets -2/-2 |
| Consult the Necrosages | `c9edddb4-0d60-4d21-8887-51d943c6a31f` | `{1}{U}{B}` | Sorcery | target player draws two; target player discards two |
| Defend the Campus | `274c2781-f40a-49b4-a039-669739beaab6` | `{3}{W}` | Instant | creatures you control get +1/+1; destroy target creature with power 4 or greater |
| Fortify | `52ea24d4-d33d-40fc-8ffc-09ae625b908f` | `{2}{W}` | Instant | creatures you control get +2/+0; creatures you control get +0/+2 |
| Go Forth | `a4f3df30-383b-47ad-8576-0ee69349faf5` | `{G}` | Instant | search your library for a basic land card, reveal it, put it into your hand, then shuffle; target creature gets +2/+2 |
| Perfected Theory | `d824a319-fa74-42e4-9cbe-dba1576d6bad` | `{U}` | Instant | target creature has base power and toughness 1/1; target creature has base power and toughness 4/5 |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v118/families/02-two-mode-commands/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 0 / 2 /
0 / 0**.

Fortify's two pinned 2013-07-01 rulings are **EXERCISED**:

1. *"You choose the mode as you cast Fortify, not as it resolves."* — the canary casts the +2/+0
   mode and asserts the unchosen +0/+2 mode never applies.
2. *"Creatures that come under your control after Fortify resolves won't get the chosen bonus."* —
   `q118_modal_fortify_toughness_mode_and_later_arrivals` creates a creature after resolution and
   asserts its printed 2/2 body is unchanged.

Every other member has no card-specific ruling. The modes themselves are governed by CR 700.2,
601.2b-c, 115.1, 611.2c-d, 613.4b-c, 701.8, 701.9, 701.23 and 608.2b, all cited in the RON header
comments.

## The stable typed shape

`CardFace::modal_spell` with `min_modes: 1`, `max_modes: 1`, exactly two modes and exactly one
printed effect per mode. The shared primitive is one modal spell entry; each mode is an independent
shipped typed leaf. No mode carries a second clause or an optional additional cost, so the band is
the simple single-primitive 3–10 cohort rather than a multi-clause composition.

## Copy from / differences / distinguishing tests

| Card | Mode 1 copy from | Mode 2 copy from | Distinguishing tests |
|---|---|---|---|
| Auntie's Sentence | Dai Li Indoctrination's controller-chooses `ChooseHandCards` | Disfigure's `PumpTarget(-2/-2)` | `q118_modal_canary_hardest_aunties_sentence_reveal_choice`, `q118_modal_aunties_sentence_shrink_mode_kills_a_two_toughness_creature` |
| Consult the Necrosages | Inspiration's `TargetPlayerDraws(2)` | Shredder's Revenge's `ChooseHandCards(Discard, 2, AnyPlayer)` | `q118_modal_consult_the_necrosages_draw_mode_draws_two`, `..._discard_mode_discards_two` |
| Defend the Campus | Heroic Reinforcements' controlled-team +1/+1 | Moment of Valor's power-4 destroy | `q118_modal_defend_the_campus_pump_mode_pumps_only_your_team`, `..._destroy_mode_rejects_power_three` |
| Fortify | Zealous Display's controlled-team +2/+0 | Shield Wall's controlled-team +0/+2 | `q118_modal_canary_simplest_fortify_power_mode_pumps_your_team`, `q118_modal_fortify_toughness_mode_and_later_arrivals` |
| Go Forth | Lay of the Land's basic-land-to-hand search | Giant Growth's +2/+2 | `q118_modal_go_forth_search_mode_finds_a_basic_land`, `q118_modal_go_forth_pump_mode_grants_two_two` |
| Perfected Theory | Diminish's base 1/1 | Square Up's base-P/T shape with the printed 4/5 | `q118_modal_perfected_theory_base_one_keeps_counters`, `..._base_four_five` |

The family also carries one shared stale-target scenario,
`q118_modal_stale_sole_target_does_not_resolve_the_unchosen_mode`, which destroys the sole target of
Defend the Campus' destroy mode in response: the spell fizzles and the unchosen pump mode never
applies.

## Canaries and ordering

- **Simplest: Fortify.** Two untargeted team modes; the canary proves the chosen mode resolves and
  the other does not.
- **Hardest: Auntie's Sentence.** A hidden-information controller choice over the opponent's
  revealed hand with a nonland-permanent eligibility filter, plus a separate targeted shrink mode.

## Intended red, then green

- Fortify: `red-fortify-canary.log` — `MissingCard("fortify")`; `green-fortify-canary.log` — 1 passed.
- Auntie's Sentence: `red-aunties-sentence-canary.log` — `MissingCard("aunties_sentence")`;
  `green-aunties-sentence-canary.log` — 1 passed.
- Family green: `green-modal-family.log` — 13 passed, 0 failed.

## Tests

`tricerules-core/tests/scenario/q118_batch_a.rs` — thirteen family-02 scenarios covering both
canaries, the opponents' team exclusion, the later-arrival ruling, controller/affected-player choices
with public reveal and selectable flags over a two-eligible-card hand, the nonland-permanent and
power filters, the basic-land search boundary including a nonbasic land, base-P/T with a counter,
and the shared fizzle path.

`tricerules-cards/tests/q118_batch_a.rs` — `q118_modal_commands_map_two_one_line_modes`,
`q118_modal_commands_pin_printed_payload_parameters`, the batch identity test and the fingerprint
test.

## Presentation

Line 1 is `Choose one —`, mapped to `/faces/0/modal_spell`; lines 2 and 3 map to
`/faces/0/modal_spell/modes/0` and `/1`. Target groups live inside each mode, never on the shared
face. Full presentation audit: `problems: 0` (`presentation-audit.log`).

## Fingerprints

The single queue-v118 refresh added the six rows with no unrelated drift. `update-card-data.ps1
-Mode Check` is rerun after review confirmation.

## Review and gate

Round 1 on bundle `c30574f3bf69524a0152f818aa973f11c3e6b0ca4c009528c8d8d1073ee726c8` found no
card-definition semantic defect. It required evidence for the basic-land boundary and the
restrictive target/player scopes, plus the actual-card hidden-hand visibility and multi-card choice.
Those were added: a `taiga` nonbasic-land rejection and one-shuffle assertion for Go Forth;
`OpponentPlayer`/`Creature`/`BasicLand` target pins; public-reveal, full-hand candidate and
selectable-flag assertions with two eligible nonland permanents for Auntie's Sentence; and a second
controlled creature for Fortify. Round 2 on bundle
`b2473b97c40d020229c1b40d46a697b4597aaca8c53fad50ed845081c17e6bf6` approved the semantic delta and
found only stale focused logs from an intermediate test file; those logs were regenerated on the
final content, accepted as evidence-only corrections under the two-round policy. Accepted nits: the
Square Up analogue is the base-P/T shape with the printed 4/5, not a 4/5 reprint; the test inspects
`public_reveal`'s presence and zone owner while the shared Coercion regression owns the primitive's
reveal-card contents. The consolidated queue-v118 gate runs on the unchanged reviewed tree after
the post-review map confirmation.
