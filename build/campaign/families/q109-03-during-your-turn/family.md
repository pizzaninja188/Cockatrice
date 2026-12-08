# queue-v109 family 03 — during your turn

Four creatures whose shared typed entry is the exact
`ConditionalSelfModifier(condition: ActivePlayer(players: Controller))` form Daggersail Aeronaut
ships, each with at most one further shipped rider shape.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-during-your-turn |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v109/` |
| Batch gate | **`verify-3316f064-e4ee-466b-9890-96e3e1de5eba` PASS (exit 0)** — one consolidated queue-v109 gate on the frozen reviewed tree, covering all three families (13 cards), with `-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml` |
| Reviewed product | bundle r2 `da74685d7e7f869b92520a491ae7886621b8c08a57a00b016dbafebbe0a65aa3`, reproducible from `build/campaign/queue-v109/review/manifest-r2.json` |
| Status | **verified** — independent review approved (family 03 round 2) or evidence-only round-2 findings accepted and fixed; batch gate exit 0; commit `5598321aa`; remote `5598321aa164cc70b228b7efc70fec091406020c` |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Conditional effect | Rider |
|---|---|---|---|---|---|---|
| Hookblade Veteran | `bad2385b-6981-46fa-a012-d3992c3bc118` | `{U}` | Creature — Human Assassin | 1/2 | has flying on your turn | none |
| Shuttle Ace | `4b5b0864-7ddd-497d-a7d6-a31c49bb9c7b` | `{4}{W}` | Creature — Kelpien Pilot | 4/4 | has flying on your turn | becomes-tapped: gain 2 life |
| Skilled Battlecarver | `4fc7c7a0-bfff-4833-a0d0-a38dc29e9dfb` | `{1}{R}` | Creature — Human Warrior | 2/1 | has first strike on your turn | `{1}{R}`: +1/+0 |
| Skophos Reaver | `4bc0bdd5-32da-46df-b624-29a709efc676` | `{2}{R}` | Creature — Minotaur Warrior | 2/3 | gets +2/+0 on your turn | Madness `{1}{R}` |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v109/families/03-during-your-turn/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Skophos Reaver carries the nine
pinned **2022-12-08 madness rulings**; the other three have none (read from the pinned rulings file,
not assumed). The madness rulings are dispositioned in the table below.

| Ruling | Disposition |
|---|---|
| Discarding a madness card during a resolution moves it to exile immediately | **NOT EXERCISED by this family.** The `issue_197_discard` and `q73_batch_a` fixtures own it; Skophos Reaver's scenario does not discard it. |
| A discarded madness card still counts as discarded | **NOT EXERCISED.** No discard-trigger observer is in this scenario. |
| Madness cast during a cost resolves before the spell that paid it | **NOT EXERCISED.** No cost-discard is in this scenario. |
| Total cost versus mana value | **NOT EXERCISED.** No madness cost is paid here. |
| Madness ignores timing rules based on card type | **NOT EXERCISED.** No madness cast is made here. |
| Declining the madness cast puts the card in the graveyard, finally | **NOT EXERCISED.** No offer is made here. |
| Cards are discarded only from hand | **N/A.** No discard occurs in this scenario. |
| A madness spell on the stack resolves like any other | **NOT EXERCISED.** No madness cast is made here. |
| Madness works independently of the discard cause | **NOT EXERCISED.** No discard occurs here. |

The honesty point: this family asserts only that the **printed `Madness(cost)` static exists at the
printed cost and is a separate static entry** from the conditional modifier. End-to-end madness
behaviour is owned by the reused fixtures (`issue_197_discard`, `q73_batch_a`, `q98_batch_b`) and is
**not re-run against these four cards**. The family record does not claim the nine ruling legs; the
table above records each as not exercised here.

## The stable typed shape

`static_abilities[0]` is `ConditionalSelfModifier` with
`condition: ActivePlayer(players: Controller)`, and exactly one of:

- `keywords: [Flying]` and `delta: (0, 0)` — Hookblade Veteran, Shuttle Ace
- `keywords: [FirstStrike]` and `delta: (0, 0)` — Skilled Battlecarver
- `keywords: []` and `delta: (2, 0)` — Skophos Reaver

The riders are deliberately four different shapes: no second entry, a `WheneverSelfBecomesTapped`
trigger, a printed pump activation, and a printed `Madness` static. The registry test asserts this
distribution, so a future change collapsing the family to "four cards that get a keyword" fails.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Hookblade Veteran | Daggersail Aeronaut (granted flying under `ActivePlayer`) | Blue 1/2, no rider | `q109_during_your_turn_cards_cast_with_exact_printed_characteristics`, `…modifiers_end_on_the_opponents_turn`, `…flying_restricts_blocking` |
| Shuttle Ace | Daggersail Aeronaut + Samite Herbalist (`WheneverSelfBecomesTapped` → `GainLife`) | Life gain of 2 rather than 1, no scry | `…cast_with_exact_printed_characteristics`, `…modifiers_end_on_the_opponents_turn`, `…are_one_family_of_four_distinct_rider_shapes` |
| Skilled Battlecarver | Fresh-Faced Recruit (`ActivePlayer` + `FirstStrike`) + Bellows Lizard (`Mana("{1}{R}")` self pump) | Both entries on one face | `…cast_with_exact_printed_characteristics`, `…modifiers_end_on_the_opponents_turn`, `…skilled_battlecarver_pump_is_exact` |
| Skophos Reaver | Hardy Veteran (`ActivePlayer` + P/T delta) + Arrogant Wurm (`Madness(cost)`) | P/T delta rather than a keyword; madness on the second line | `…cast_with_exact_printed_characteristics`, `…modifiers_end_on_the_opponents_turn`, `…skophos_reaver_madness_static_is_printed` |

Reused evidence: `conditional_characteristics.rs` (`daggersail_aeronaut_has_flying_only_during_its_controllers_turn`)
owns the continuously reevaluated condition, `q34_during_turn_pump_batch` owns the P/T delta, and
`issue_197_discard` owns madness end to end.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The off-turn
assertion reaches the opponent's main phase by the reviewed flash fixture's pass sequence rather
than by re-running `advance_to_main1_from_game_start`, which asserts the fresh turn's upkeep step.

## Canaries and ordering

- Simplest: **Hookblade Veteran** — one conditional keyword and nothing else.
- Hardest: **Skophos Reaver** — a P/T delta rather than a keyword, plus a second static entry whose
  cost must not be confused with the conditional modifier.

## Intended red, then green

- **Red on the final frozen bytes** (round-2 re-run with all thirteen RONs absent):
  `build/verification-logs/20261208-082059-620-q109-r2-red-final-bytes.log` — **all 17** scenarios
  failed, including all five family-03 scenarios.
- **Green on the final frozen bytes:**
  `build/verification-logs/20261208-082342-510-q109-r2c-scenarios.log` (17 scenarios, exit 0) and
  `build/verification-logs/20261208-082650-646-q109-r2c-registry.log` (8 registry tests, exit 0).

## Probes run

| Probe | Observed red | md5 before / after |
|---|---|---|
| Skophos Reaver `delta_power: 2 → 3` | `q109_during_your_turn_cards_cast_with_exact_printed_characteristics` fails at "skophos_reaver: on-turn power" | `1408006cad10123a0812a551a3882113` / identical |

**Review round 1 caught a vacuous assertion.** Hookblade Veteran's flying half asserted only that the
ground pair was absent from the offer list, which is also true when the list is empty for an unrelated
reason. The scenario now offers a reach creature first as a positive control, then requires the
ground pair to be absent and the ground block to be rejected; it is renamed
`q109_during_your_turn_flying_restricts_blocking` and the first-strike wording was dropped from its
name, since first strike is covered structurally and by `effective_keyword`. The round also required
the Shuttle Ace life payload to be pinned (it now asserts
`GainLife { amount: Fixed(2), who: Controller }`), not merely its trigger condition.

## Tests

- `tricerules-core/tests/scenario/q109_batch_c.rs` — five scenarios covering all four members.
- `tricerules-cards/tests/q109_batch.rs` — `q109_during_your_turn_cards_map_the_active_player_condition`,
  `q109_during_your_turn_cards_keep_their_second_printed_entry_separate`,
  `q109_during_your_turn_cards_are_one_family_of_four_distinct_rider_shapes`, plus the shared
  fingerprint guard.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Hookblade Veteran | 1 | `/faces/0/static_abilities/0` |
| Shuttle Ace | 1, 2 | `/faces/0/static_abilities/0`, `/faces/0/triggered_abilities/0` |
| Skilled Battlecarver | 1, 2 | `/faces/0/static_abilities/0`, `/faces/0/activated_abilities/0` |
| Skophos Reaver | 1, 2 | `/faces/0/static_abilities/0`, `/faces/0/static_abilities/1` |

No `Fallback` and no fragment selector. `q109_batch_fingerprints_match_the_pinned_oracle_text` pins
the normalized Oracle text.

## Fingerprints

All four were added by the single v109 refresh: 13 new fingerprint rows and 13 checklist flips, with
no unrelated drift.

## Review and gate

Round 1 review returned **changes required** on evidence, not card data: the Shuttle Ace life payload
was unpinned, Hookblade Veteran's flying assertion was negative-only and therefore vacuous, and this
record overclaimed madness coverage. All three were fixed (payload pinned to
`GainLife { amount: Fixed(2), who: Controller }`; a reach blocker added as a positive control and the
test renamed `…flying_restricts_blocking`; the ruling table and the paragraph beneath it rewritten to
claim only the printed static). Round 2 (delta) returned **approved**. Remaining items were accepted
nits and were fixed without another round: the pump debit asserts the full six-tuple, the off-turn
observation asserts `TurnStep::Main1`, the map symbols point at `/definition` and `/trigger`, and the
Shuttle Ace and Skophos Reaver maps cite the payload/cost fixtures.

Batch gate: **PASS exit 0** (`verify-3316f064`), 12,702 tests. Push: `5598321aa` on `origin/card-campaign`, remote SHA verified.
