# q205-02-mass-flying-damage (4 cards)

Queue-v205 family 2 (multi-clause composition, 4 cards). All four are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v205/families/q205-02-mass-flying-damage/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v205/revalidation.tsv` (4 PASS). Pinned ruling counts: Claws of Wirewood 1
(2008-10-01 cycling); Hurricane 1 (2004-10-04 flying checked on resolution); Squall Line 0;
Rockcaster Platoon 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Claws of Wirewood | 4ef6ec4a-bbd2-487f-98c2-c0e78aebb550 | Claws of Wirewood deals 3 damage to each creature with flying and each player. / Cycling {2} | `tricerules/tricerules-cards/data/claws_of_wirewood.ron`; `authoring/review-maps/claws_of_wirewood.json` |
| Hurricane | 9c021685-4017-49c7-9f58-2ae0243361a0 | Hurricane deals X damage to each creature with flying and each player. | `tricerules/tricerules-cards/data/hurricane.ron`; `authoring/review-maps/hurricane.json` |
| Squall Line | cdf9fab2-bfdb-4bf3-a06a-b21e07600e23 | Squall Line deals X damage to each creature with flying and each player. | `tricerules/tricerules-cards/data/squall_line.ron`; `authoring/review-maps/squall_line.json` |
| Rockcaster Platoon | 3bc82914-1524-4d57-8b38-9788867a4046 | {4}{G}: This creature deals 2 damage to each creature with flying and each player. | `tricerules/tricerules-cards/data/rockcaster_platoon.ron`; `authoring/review-maps/rockcaster_platoon.json` |

## Typed semantics and shipped analogues

All four implement the same printed scope as a two-effect ordered pair matching Fire Tempest /
Bloodfire Colossus: `DamageAll(kind: (kind: Creature, required_keywords: [Flying]))` followed by
`DamagePlayer(who: EachPlayer)` at the printed amount:

- **Claws of Wirewood** `{3}{G}` Sorcery: fixed `Amount::Fixed(3)` for both effects, plus the
  hand-zone activated ability `costs: [Mana("{2}"), DiscardSelf]`, `source_zone: Hand`,
  `effect: [Draw(count: 1)]` copied from Barkhide Mauler / Beneath the Sands Cycling {2}.
- **Hurricane** `{X}{G}` Sorcery: both effects amount `Amount::X`, copied from Corrosive Gale's
  `DamageAll(amount: "X", flying)` and Fire Tempest's player half.
- **Squall Line** `{X}{G}{G}` Instant: identical effects at the printed instant type and cost.
- **Rockcaster Platoon** `{5}{W}{W}` 5/7 Creature — Rhino Soldier: activated ability
  `{4}{G}` (no tap or sacrifice) with fixed `Amount::Fixed(2)` for both effects; copied from
  Bloodfire Colossus's activated sweep without the sacrifice cost.

CR 120.2/120.3 (damage to each creature and each player), 119.3 (damage causes life loss), 702.9a
(flying), 704.5g (lethal damage), 514.2 (damage clears at cleanup), 107.3a-b (choose X as cast),
702.29a-b (cycling as a hand-zone activated ability), 304.1/601.1 (instant) and 602.1/602.2
(activated ability/cost). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **Claws of Wirewood (2008-10-01)**: "Cycling is an activated ability. Effects that interact with
  activated abilities (such as Stifle or Rings of Brighthearth) will interact with cycling. Effects
  that interact with spells (such as Remove Soul or Faerie Tauntings) will not." Dispositioned by
  implementing cycling as a hand-zone activated ability (source_zone Hand, Mana + DiscardSelf)
  and exercising activation, cost rejection, zone restriction and draw in
  `q205_canary_mass_flying_simplest_claws_of_wirewood_deals_three_to_flyers_and_players` and
  `q205_claws_of_wirewood_cycling_is_hand_activated_and_rejects_illegal_costs`.
- **Hurricane (2004-10-04)**: "Whether or not a creature has flying is only checked on resolution."
  Dispositioned in `q205_canary_mass_flying_hardest_hurricane_x_damage_checks_flying_at_resolution`:
  Aerial Maneuver grants flying to a ground creature in response to Hurricane, and that creature
  takes the X damage when Hurricane resolves; the engine does not target at cast time.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q205_batch_a.rs`; registry module
`tricerules/tricerules-cards/tests/q205_batch_a.rs`.

- `q205_canary_mass_flying_simplest_claws_of_wirewood_deals_three_to_flyers_and_players`:
  exact `{3}{G}`, flying creatures on both sides take lethal 3 and die, nonflyers untouched, both
  players to 17, plus Cycling {2} from hand discards and draws one with no damage.
- `q205_canary_mass_flying_hardest_hurricane_x_damage_checks_flying_at_resolution`: exact X=2
  `{2}{G}`, flying creatures on both sides hit, nonflying ground untouched, both players to 18,
  and a creature granted flying in response is dealt 2 (resolution-time flying check).
- `q205_mass_flying_damage_cast_costs_bodies_and_underfunded_rejections`: exact cast costs for
  Claws/Hurricane/Squall Line and Rockcaster body 5/7; underfunded casts for all four rejected
  without spending mana or reaching the stack.
- `q205_mass_flying_damage_shared_scope_applies_to_flyers_and_each_player`: all four cards hit a
  surviving 1/4 own flyer (expected damage), kill an opponent flyer, leave two nonflyers undamaged,
  reduce each player's life by the printed/X amount, show Rockcaster untapped/repeatable, and clear
  marked damage at cleanup.
- `q205_hurricane_and_squall_line_x_zero_varied_x_and_instant_timing`: X=0 deals zero for both,
  X=3 deals 3 to flyers and each player, and Squall Line is cast on the opponent's main phase as
  an instant for X=1.
- `q205_claws_of_wirewood_cycling_is_hand_activated_and_rejects_illegal_costs`: Cycling {2}
  rejects one mana atomically, pays two and draws, and is rejected from graveyard and battlefield.
- `q205_rockcaster_platoon_activation_costs_and_rejections`: body 5/7, `{4}{G}` exact activation,
  underfunded and wrong-color rejections, foreign-controller rejection after priority pass, no tap
  cost, repeatable activation; exact life loss on both players.
- Registry `q205_batch_identity_matches_the_pinned_bulk`,
  `q205_cards_fingerprint_match_pinned_oracle_text` and
  `q205_mass_flying_damage_cards_match_printed_shapes` assert identity, costs, types, bodies,
  colors/color identity, flying filter, EachPlayer recipient, X/fixed amounts and cycling shape.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking, privacy or
physical-identity path).

## MTG applicability

All four cards are Commander-legal and fully represented. CR 120.2/120.3, 119.3, 702.9a, 704.5g,
514.2, 107.3a-b, 702.29a-b, 304.1/601.1 and 602.1/602.2 apply; both pinned rulings are
dispositioned above and no simplification or unsupported clause remains.

## Evidence

- Red canaries `build/campaign/queue-v205/evidence/20261221-132808-797-q205-red-canaries.log`
  (exit 101).
- Green canaries `build/campaign/queue-v205/evidence/20261221-134402-268-q205-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v205/evidence/20261221-135729-750-q205-scenario-tests.log`
  (exit 0, 22/22) and focused registry
  `build/campaign/queue-v205/evidence/20261221-141248-938-q205-registry-tests.log` (exit 0, 5/5).
- Final preparation `build/campaign/queue-v205/evidence/20261221-142404-q205-prepare.log`
  (exit 0: formatting, canonical IDs, conformance, all 27 exact focused tests, authoring lint,
  14 direct-RON maps, idempotent Refresh and checklist validation).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7359 -> 7373), no unrelated
  drift.

## Review

- Round 1 frozen bundle SHA-256
  `eab335ad41ff0cad61b2019438184a7d356895c8af50bc4ad9e14a63956b9ac2`: **approved for reviewed
  semantics**, no blocking defects, no missing evidence. Accepted non-blocking nit without another
  review: the Cycling test could additionally assert `spells_cast` is unchanged and one activated
  ability is on the stack to make the pinned 2008-10-01 ruling directly observable; the typed
  hand-zone activated-ability path and command evidence already cover it.

## Batch gate and delivery

Full batch gate on committed final tree `ec96af1d0af5ee74adf95cd603d301d0fdda946d` (product commit)
via `build/campaign/run-final-gate.sh`: passing gate
`verify-567bf7d8-1d05-4693-a78b-cc0c6ccdaea9` PASS exit 0
(`build/campaign/queue-v205/evidence/20261221-145356-q205-gate-batch-v205.log`, summary
`build/verification-logs/verify-567bf7d8-1d05-4693-a78b-cc0c6ccdaea9/summary.json`): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy and
the full Rust suite passed: **14,873 passed / 0 failed / 1 ignored across 21 suites**. The full
combined batch gate covers all three queue-v205 families:
`q205-01-omen-enchantments`, `q205-02-mass-flying-damage` and
`q205-03-sacrifice-damage-target` (14 cards). The product commit was pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`ec96af1d0af5ee74adf95cd603d301d0fdda946d`. Manual/GUI acceptance: **N/A**.
