# q182-02-heroic-simple-extensions (5 cards)

## Selection

Queue-v182 family 2, five cards. The stable typed shape is one
`WheneverSelfBecomesTarget(source: SpellCast, source_controller: Controller)` trigger with one
simple typed effect composition per card, reusing shipped heroic trigger, counter, scry,
team-counter, block-restriction, tap/skip-untap and graveyard-return contracts. No new typed
contract, engine, protobuf, relay or client change. This is the simple cohort 3–10 band.

Cards: Battlewise Hoplite; Phalanx Leader; Arena Athlete; Wavecrash Triton; Tethmos High
Priest.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v182/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v182/families/q182-02-heroic-simple-extensions/`. Pinned
inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 416de3dd-c15d-4596-9386-5cac53302724 | Battlewise Hoplite | {W}{U} | Creature — Human Soldier | 2/2 | Heroic — put a +1/+1 counter on this creature, then scry 1. | 7 (2013-09-15 heroic/scry/sequence/fizzle) |
| 857db7e0-254a-4920-a71d-9bab6555342f | Phalanx Leader | {W}{W} | Creature — Human Soldier | 1/1 | Heroic — put a +1/+1 counter on each creature you control. | 3 (2013-09-15 heroic) |
| 4dfea3bf-dfd1-4abd-a17e-f3a07488a069 | Arena Athlete | {1}{R} | Creature — Human | 2/1 | Heroic — target creature an opponent controls can't block this turn. | 3 (2013-09-15 heroic) + 2018-12-07 block ordering |
| 2a7e68ed-156c-4680-851b-ae8de4a808a5 | Wavecrash Triton | {2}{U} | Creature — Merfolk Wizard | 1/4 | Heroic — tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step. | 4 (2013-09-15 heroic) + controller tracking/already tapped |
| f922150c-8f79-412b-a611-59064e3e3cea | Tethmos High Priest | {2}{W} | Creature — Cat Cleric | 2/3 | Heroic — return target creature card with mana value 2 or less from your graveyard to the battlefield. | 3 (2014-04-26 heroic) + 2018-12-07 X=0 in graveyard |

## Rules and clauses

CR 603.2/115.9b (heroic triggers on the controller's cast spell targeting this creature), 603.2c
(one trigger per spell), 115.1/601.2c (chosen targets), 608.2b (stale/unavailable target), 115.3,
400.7/701.8 (graveyard return is a new battlefield object), 122.1 (+1/+1 counters), 701.22
(Scry), 701.26/502.3/611.2a (tap and skip next untap), 509.1b (blocking restriction), 611.2a/514.2
(until-end-of-turn expiry), 119.3, 121.1 and 608.2c (ordered instructions). Every printed clause
is **EXERCISED**:

- **Shared heroic trigger semantics (all five cards):** detected exact 2013-09-15/2014-04-26
  heroic rulings are exercised by `q182_heroic_extensions_cast_at_exact_costs_with_printed_bodies`,
  `q182_heroic_extensions_reject_underfunded_casts_atomically`,
  `q182_heroic_extensions_ignore_non_targeting_opponent_and_other_spells`,
  `q182_heroic_extensions_fire_once_per_seeds_of_strength_naming_the_hero_thrice` (three target
  references name the hero; exactly one trigger and one effect),
  `q182_heroic_extensions_do_not_retrigger_for_a_twincast_copy` (copied spell adds no trigger)
  and `q182_heroic_extensions_still_resolve_before_a_countered_targeting_spell` (effect resolves
  before the targeting spell even when that spell is countered). Changed-target ruling is
  **N/A** because no implemented effect changes spell targets (copy path exercised).
- **Battlewise Hoplite:** exact `{W}{U}` 2/2 Human Soldier; +1/+1 counter then private scry 1;
  sequence, keep-top and bottom branches, over-selection rejection, privacy (`public_reveal`
  none), counter already applied before scry, and Giant Growth resolving after are exercised by
  `q182_battlewise_hoplite_heroic_counter_precedes_private_scry_keep_or_bottom` and the shared
  tests. Pinned scry ordering/keep-bottom/sequence rulings are exercised; the
  "all targets illegal prevents scry" ruling is **N/A** because this targetless triggered
  ability has no separate targets.
- **Phalanx Leader:** exact `{W}{W}` 1/1 Human Soldier; one +1/+1 counter on each creature you
  control (self and teammate, opponent excluded) before Giant Growth, with copy/seeds/countered
  single-counter outcomes, exercised by
  `q182_canary_heroic_simplest_phalanx_leader_puts_counter_on_each_controlled_creature` and the
  shared tests.
- **Arena Athlete:** exact `{1}{R}` 2/1 Human; mandatory target creature an opponent controls
  (own creature, artifact, nonexistent object and player rejected); chosen creature cannot block
  any attacker, unchosen creature remains legal, restriction expires at cleanup; resolving after
  a blocker was declared leaves the block and blocker in combat; mandatory trigger with no legal
  target is removed and Giant Growth still resolves, exercised by
  `q182_arena_athlete_heroic_restricts_chosen_opponent_creature_and_expires`,
  `q182_arena_athlete_heroic_resolving_after_a_block_keeps_the_blocker_in_combat` and
  `q182_targeted_heroic_triggers_are_removed_when_no_legal_target_exists`.
- **Wavecrash Triton:** exact `{2}{U}` 1/4 Merfolk Wizard; mandatory target creature an opponent
  controls (own/noncreature/player rejected); tap then skip only that creature's controller's
  next untap step, following untap recovers; already-tapped target still skips; skip follows
  the creature across a controller change; stale target fizzle; no-legal-target trigger removal
  exercised by `q182_wavecrash_triton_heroic_taps_target_and_skips_only_its_next_untap`,
  `q182_wavecrash_triton_already_tapped_target_and_controller_change`,
  `q182_wavecrash_triton_stale_target_fizzles` and
  `q182_targeted_heroic_triggers_are_removed_when_no_legal_target_exists`.
- **Tethmos High Priest:** exact `{2}{W}` 2/3 Cat Cleric; mandatory own graveyard creature card
  with mana value <= 2 (too-large, noncreature, opponent-graveyard rejected); chosen card returns
  untapped to battlefield before Giant Growth; an {X}{U}{U} card counts X=0 (mana value 2) and
  returns as a 1/1 with no X draw; stale target leaving graveyard fizzles; no-legal-target
  trigger removal exercised by
  `q182_canary_heroic_hardest_tethmos_high_priest_returns_small_creature_before_spell`,
  `q182_tethmos_high_priest_x_card_is_zero_mana_value_and_stale_target_fizzles` and
  `q182_targeted_heroic_triggers_are_removed_when_no_legal_target_exists`.
- **Presentation/map:** every card maps its single heroic line to
  `/faces/0/triggered_abilities/0` and its effect paths (and explicit targeting group path for
  Arena Athlete and Wavecrash Triton). Tethmos uses the shipped legacy derived graveyard target
  from `MoveGraveyardCards` (Driver of the Dead shape) with no explicit targeting block.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Battlewise Hoplite | `Setessan Oathsworn` heroic trigger + `Augury Owl` Scry + q181 `PutCounters` | Printed `{W}{U}` 2/2, ordered `[PutCounters(Source,1), Scry(1)]` |
| Phalanx Leader | `Setessan Oathsworn` heroic trigger + `The_Crystal's_Chosen`/`Inspiring_Roar` `PutCountersAll` | Printed `{W}{W}` 1/1, `filter.controller: Some(YouControl)`, self included |
| Arena Athlete | q181 block restriction / `Sower of Chaos` chosen `cant_block` + heroic trigger | Printed `{1}{R}` 2/1, target/scope `controller: Opponent`, min 1 max 1 |
| Wavecrash Triton | `Frost Trickster`/`Watertrap Weaver` `Tap` + `SkipNextUntap` + heroic trigger | Printed `{2}{U}` 1/4, target/scope `controller: Opponent`, min 1 max 1 |
| Tethmos High Priest | `Driver of the Dead` `MoveGraveyardCards(Battlefield, mv<=2)` + heroic trigger | Printed `{2}{W}` 2/3, creature-only own graveyard target, legacy derived target |

## Canaries and tests

- Simplest canary: **Phalanx Leader**
  (`q182_canary_heroic_simplest_phalanx_leader_puts_counter_on_each_controlled_creature`).
- Hardest canary: **Tethmos High Priest**
  (`q182_canary_heroic_hardest_tethmos_high_priest_returns_small_creature_before_spell`).
- Family tests: shared cast/underfunded/ignore/Seeds/Twincast/countered tests plus
  `q182_battlewise_hoplite_heroic_counter_precedes_private_scry_keep_or_bottom`,
  `q182_arena_athlete_heroic_restricts_chosen_opponent_creature_and_expires`,
  `q182_arena_athlete_heroic_resolving_after_a_block_keeps_the_blocker_in_combat`,
  `q182_wavecrash_triton_heroic_taps_target_and_skips_only_its_next_untap`,
  `q182_wavecrash_triton_already_tapped_target_and_controller_change`,
  `q182_wavecrash_triton_stale_target_fizzles`,
  `q182_tethmos_high_priest_x_card_is_zero_mana_value_and_stale_target_fizzles`,
  `q182_targeted_heroic_triggers_are_removed_when_no_legal_target_exists`.
- Registry:
  `mechanic_registry::q182_batch_a::q182_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q182_batch_a::q182_heroic_extensions_match_printed_shapes`,
  `mechanic_registry::q182_batch_a::q182_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v182/evidence/q182-red-canaries.log`, exit 101,
pre-definition run: five canaries reported MissingCard and Valley Rannet reported
Illegal("no such activated ability")); simplest green (`q182-green-simplest-2.log`, exit 0, exact filtered 1/1); hardest
green (`q182-green-hardest-2.log`, exit 0, exact filtered 1/1); all six canaries green
(`q182-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
34/34); focused registry green (`registry-tests.log`, exit 0, 5/5); preparation
(`evidence-preparation.log`, exit 0) with 39 exact focused tests, formatting, lint, 16 maps and
idempotent metadata Refresh; metadata Refresh (`metadata-refresh.log`, exit 0) added 16
fingerprint rows and 16 checklist flips plus implemented-count line with no unrelated drift.

## Presentation, privacy and acceptance

Every printed line maps to its typed trigger/effect/targeting nodes in the review maps. Scry is
a private look (`public_reveal` none; visible only to controller). No new interactive,
networking, privacy or physical-identity surface changed beyond existing shared target prompts,
public counter/tap/combat/zone display, and private scry. Manual/GUI acceptance is **N/A**
beyond existing shared prompts and public zone/combat display. MTG applicability: all five cards
are Commander-legal, normal single-face printed cards; current CR citations above govern their
mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q182-02-heroic-simple-extensions`, SHA-256
`15097c6202e838e25129df9a02666b6055f06767a1d6e33eff9647a889f342f3`: **approved for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
were fixed as evidence/wording only: the red-canary sentence now accurately says five canaries
reported `MissingCard` and Valley Rannet reported `Illegal("no such activated ability")`; map
covers wording no longer claims life-total assertions in the exact-cost test, no longer
attributes stale-target fizzling to the Tethmos canary, and says the Arena target cannot block
rather than blocking multiple attackers. No semantic definition, map mapping or test expectation
changed; the family review approval remains valid without another round.

## Batch gate

`verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q182-01-double-typecycling-creatures`..`q182-03-keyword-only-creatures` (16 cards):
Git diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,319 passed / 0 failed / 1 ignored across 21 suites** (the
14,280 q181 baseline plus 39 new q182 tests: 34 scenario, 5 registry). Logs:
`build/campaign/queue-v182/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b/summary.json`. Product
commit `0af4809cbe138dd8ddfdc4a82b7d51afd61ba163`; remote `origin/card-campaign` matched that
SHA after the push.
