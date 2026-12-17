# q181-03-heroic-simple-effects (5 cards)

## Selection

Queue-v181 family 3, five cards. The stable typed shape is one
`WheneverSelfBecomesTarget(source: SpellCast, source_controller: Controller)` trigger with one
simple typed effect (`PutCounters(count: 3)`, `GainLife(amount: 2)`, `Draw(count: 1)`,
`Scry(count: 1)` or `DamageTarget(amount: 2, target: AnyTarget)`); printed Flying on Chorus of
the Tides. No new typed contract, engine, protobuf, relay or client change.

Cards: Centaur Battlemaster; Setessan Battle Priest; Triton Fortune Hunter; Chorus of the Tides;
Labyrinth Champion.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v181/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v181/families/q181-03-heroic-simple-effects/`. Pinned inputs:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| 4b854749-f3a5-4199-bbfa-83090b8ccc25 | Centaur Battlemaster | {3}{G}{G} | Creature — Centaur Warrior | 3/3 | Heroic — Whenever you cast a spell that targets this creature, put three +1/+1 counters on this creature. | 2013-09-15: resolves before spell; once per spell; no trigger for copy/changed target. |
| e2886098-0309-4da5-b2e5-a06af5cfe5b8 | Setessan Battle Priest | {1}{W} | Creature — Human Cleric | 1/3 | Heroic — Whenever you cast a spell that targets this creature, you gain 2 life. | same 2013-09-15 three-ruling set. |
| f84637f0-1a04-4fd1-85d9-8e8f5d444800 | Triton Fortune Hunter | {2}{U} | Creature — Merfolk Soldier | 2/2 | Heroic — Whenever you cast a spell that targets this creature, draw a card. | same 2013-09-15 three-ruling set. |
| 48925016-8a55-4efb-84c7-dc5001baa58e | Chorus of the Tides | {3}{U} | Creature — Siren | 3/2 | Flying / Heroic — Whenever you cast a spell that targets this creature, scry 1. | 2013-09-15: same heroic rulings plus scry sequence/ordering/fizzle/general scry rulings. |
| e1a22f41-0543-4e85-8fb8-93c018b461aa | Labyrinth Champion | {3}{R} | Creature — Human Warrior | 2/2 | Heroic — Whenever you cast a spell that targets this creature, this creature deals 2 damage to any target. | same 2013-09-15 three-ruling set. |

## Rules and clauses

CR 603.2/115.9b (heroic triggers when the controller casts a spell with this creature as a
target), 603.2c (one trigger per spell even when a spell names the creature more than once),
115.1/601.2c (Labyrinth Champion's any-target is announced as the trigger is put on the stack),
119.3/119.5 (life gain), 121.1 (drawing), 701.22 (scry), 702.9a-b (flying), 120.2/120.3
(damage), 115.1 (target legality), 608.2b (stale target) and 601.2f-h (exact printed cost).

Pinned rulings are dispositioned as follows:

- Every card's 2013-09-15 "Heroic abilities will resolve before the spell that caused them to
  trigger": **EXERCISED** by both canaries and
  `q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell`, which observes
  each heroic effect while Giant Growth is still on the stack, and by
  `q181_heroic_trigger_resolves_before_giant_growth_when_giant_growth_is_countered`, where the
  heroic effect still applies after the opponent counters Giant Growth.
- Every card's 2013-09-15 "Heroic abilities will trigger only once per spell, even if that
  spell targets the creature with the heroic ability multiple times": **EXERCISED** by
  `q181_heroic_trigger_fires_once_for_multiple_target_references`, where Seeds of Strength names
  the same creature in all three target instances and exactly one heroic effect occurs.
- Every card's 2013-09-15 "Heroic abilities won't trigger when a copy of a spell is created on
  the stack": **EXERCISED** by
  `q181_heroic_trigger_does_not_repeat_for_a_copied_targeting_spell`, where Twincast copies
  Giant Growth and chooses the hero as its copy target: both Giant Growth resolutions apply but
  only one heroic effect occurs.
- Every card's 2013-09-15 "or when a spell's targets are changed to include a creature with a
  heroic ability": **N/A to the implemented trigger boundary** — no implemented card effect
  changes a spell's targets, and the trigger is authored as `TargetingSourceFilter::SpellCast`
  (cast events only), with the copied-spell non-trigger exercised above and the shared trigger
  filter unit test `target_source_filters_distinguish_casts_copies_and_abilities` covering the
  cast/copy boundary.
- Chorus of the Tides 2013-09-15 "You perform the actions stated on a card in sequence ... scry
  last": **N/A** to Chorus's Heroic trigger, whose sole action is `Scry(count: 1)`; the trigger
  resolves after the cast and before the targeting spell as asserted above.
- Chorus of the Tides 2013-09-15 "When you scry, you may put all the cards you look at back on
  top ... on the bottom ... some on top and the rest on the bottom": **EXERCISED for the scry 1
  branches** — `q181_canary_heroic_hardest_chorus_of_the_tides_flies_and_scries_before_spell`
  puts the looked-at card on the bottom (and asserts the next card becomes top), while
  `q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell` keeps the looked-at
  card on top with a private controller choice and no public reveal. A mixed top/bottom split is
  impossible with one looked-at card.
- Chorus of the Tides 2013-09-15 "Scry appears on some spells and abilities with one or more
  targets ... You won't scry": **N/A** to Chorus's heroic ability, which has no targets of its
  own (the targeting spell is the trigger event, not a target of the scry ability).
- Chorus of the Tides 2013-09-15 "You choose how to order cards returned to your library after
  scrying": **N/A** for a one-card scry, which offers no ordering choice; the retained-top and
  bottom-placement outcomes are asserted above.

Every printed clause is **EXERCISED** by actual-card scenarios:

- All five cast at their exact printed costs with printed bodies, types and keywords (Flying
  on Chorus of the Tides), and reject underfunded casts atomically without spending mana, with
  the card left in hand and no trigger/stack entry
  (`q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell`,
  `q181_heroic_cards_reject_underfunded_casts_atomically`).
- Each heroic trigger fires when the controller casts a spell targeting it and not for Lightning
  Bolt aimed elsewhere or an opponent's targeting spell
  (`q181_heroic_cards_ignore_non_targeting_and_opponent_spells`).
- Centaur Battlemaster puts exactly three +1/+1 counters (6/6 before and 9/9 after Giant
  Growth) and Setessan Battle Priest gains exactly 2 life (to 22, 4/6 after Giant Growth)
  (`q181_canary_heroic_simplest_centaur_battlemaster_puts_three_counters_before_spell`,
  `q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell`).
- Triton Fortune Hunter draws exactly one card; Chorus of the Tides has Flying and performs a
  private scry 1 (rejecting a two-card answer and reviewing placement before Giant Growth);
  Labyrinth Champion deals exactly 2 damage to any target, exercised against an opponent player
  (life 20 -> 18), a surviving 2/3 creature (2 marked damage), and a stale creature target that
  leaves in response (no damage; Giant Growth still resolves)
  (`q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell`,
  `q181_canary_heroic_hardest_chorus_of_the_tides_flies_and_scries_before_spell`,
  `q181_labyrinth_champion_heroic_damage_targets_creatures_and_fizzles_on_stale_target`).
- Copy, multiple-target-reference, opponent/non-targeting, and countered-spell paths are
  exercised as listed above.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Centaur Battlemaster | Setessan Oathsworn / Pheres-Band Thunderhoof heroic trigger | Printed count 3, printed {3}{G}{G} 3/3 Centaur Warrior |
| Setessan Battle Priest | Setessan Oathsworn heroic trigger + q180 `GainLife` | `GainLife(amount: 2)` controller recipient, printed {1}{W} 1/3 Human Cleric |
| Triton Fortune Hunter | Setessan Oathsworn heroic trigger + Draw(count: 1) trigger shape | `Draw(count: 1)`, printed {2}{U} 2/2 Merfolk Soldier |
| Chorus of the Tides | Setessan Oathsworn heroic trigger + Augury Owl `Scry(count: 1)` | Flying keyword, printed {3}{U} 3/2 Siren, trigger on line 2 |
| Labyrinth Champion | Setessan Oathsworn heroic trigger + Akoum Boulderfoot `DamageTarget(amount, AnyTarget)` targeting | Printed {3}{R} 2/2 Human Warrior, target group min 1/max 1, trigger on line 1 |

All review maps cover the exact printed lines with `/faces/0/keywords` where printed and
`/faces/0/triggered_abilities/0`, `/faces/0/triggered_abilities/0/effect/0` (plus
`/faces/0/triggered_abilities/0/targeting/groups/0` for Labyrinth Champion), and the
`WheneverSelfBecomesTarget`/`TargetingSourceFilter::SpellCast`/effect primitive references plus
executable scenario/registry test references.

## Canaries and tests

- Simplest canary: **Centaur Battlemaster**
  (`q181_canary_heroic_simplest_centaur_battlemaster_puts_three_counters_before_spell`).
- Hardest canary: **Chorus of the Tides**
  (`q181_canary_heroic_hardest_chorus_of_the_tides_flies_and_scries_before_spell`).
- Family tests: `q181_heroic_cards_cast_at_exact_costs_and_resolve_before_targeting_spell`,
  `q181_heroic_cards_ignore_non_targeting_and_opponent_spells`,
  `q181_heroic_trigger_fires_once_for_multiple_target_references`,
  `q181_heroic_trigger_does_not_repeat_for_a_copied_targeting_spell`,
  `q181_heroic_cards_reject_underfunded_casts_atomically`,
  `q181_labyrinth_champion_heroic_damage_targets_creatures_and_fizzles_on_stale_target`,
  `q181_heroic_trigger_resolves_before_giant_growth_when_giant_growth_is_countered`.
- Registry: `mechanic_registry::q181_batch_a::q181_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q181_batch_a::q181_heroic_cards_match_printed_shapes`,
  `mechanic_registry::q181_batch_a::q181_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v181/evidence/q181-red-canaries.log`, exit 101,
historical pre-definition run: all six canary identities failed with MissingCard before
definitions; the log predates final test-file cleanup and retains a removed-helper warning); simplest green
(`q181-green-simplest-3.log`, exit 0, 1/1); hardest green (`q181-green-hardest-3.log`, exit 0,
1/1); all six canaries green (`q181-green-canaries.log`, exit 0, 6/6); focused scenario green
(`scenario-tests.log`, exit 0, 22/22 across the three families); focused registry green
(`registry-tests.log`, exit 0, 5/5); preparation (`evidence-preparation.log`, exit 0) with
workspace formatting, canonical card IDs, conformance, all 27 exact focused tests, authoring
lint with `-D warnings`, 11 direct-RON review maps, and idempotent metadata Refresh; metadata
Refresh (`metadata-refresh.log`, exit 0) added 11 fingerprint rows and 11 checklist flips with no
unrelated fingerprint, fragment, exception or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; each printed keyword/ability maps to its typed field
and line. The Chorus of the Tides canary asserts that its scry 1 prompt is a private controller
choice with no public reveal; the other Chorus fixtures use the shared scry prompt. The other effects alter public battlefield/life/hand state for the
controller; Labyrinth Champion's any-target choice is announced when its trigger is put on the
stack and stale targets fizzle. No new interactive, networking, privacy or physical-identity
surface changed beyond existing shared heroic/any-target/scry prompts. Manual/GUI acceptance is
**N/A** beyond existing shared prompts and public state display. MTG applicability: all five
cards are Commander-legal, normal single-face printed cards; current CR citations above govern
their mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q181-03-heroic-simple-effects`, SHA-256
`de39941a1a418067c24b046d1272bbd1440a4d5767081f2a88277a62bca62412`: **changes required** —
(1) the six individual focused simplest/hardest green logs ran zero tests with a stale
removed-helper warning while preflight/family record claimed 1/1 or 3/3; (2) the five review
maps' semantic fixture covers contradicted the frozen tests (copy/counter/multi-target fixtures
reused single-Giant-Growth prose and wrong final bodies, exact-cost life assertions were missing
for some cards, and the Labyrinth stale-target cover overclaimed an opponent-player target);
non-blocking source-not-tapped comment and historical red-log provenance. Fixed: added printed
life-total assertions for all five cards at the end of the exact-cost test, added the source
not-tapped assertion, rewrote all five maps per fixture to match actual spells/outcomes, reran the
six exact canary logs and preparation, and updated preflight/family provenance wording. Round 2
delta review of frozen bundle `round2-delta-review-bundle-q181-03-heroic-simple-effects`,
SHA-256 `01ff16199b65941692a36fed5c385f63356772c201a8a38fd14e992844aaf26e`: **approved for
reviewed semantics**, no blocking defects or missing required evidence. Accepted non-blocking
nits: evidence-only post-delta wording changed the Triton Fortune Hunter countered-spell cover to
assert the controller hand +1/library -1 and changed non-canary Chorus privacy wording to refer to
the shared scry prompt while keeping the canary's explicit private/no-public-reveal assertion;
no card definition, map path or test semantics changed, so no further review was requested.

## Batch gate

`verify-9d0c6f2e-b378-4e10-81ea-0bc9e153e08a` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q181-01-etb-target-player-mill`..`q181-03-heroic-simple-effects` (11 cards): Git diff
check, CardData Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite. **14,280 passed / 0 failed / 1 ignored across 21 suites** (the 14,253
q180 baseline plus 27 new q181 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v181/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-9d0c6f2e-b378-4e10-81ea-0bc9e153e08a/summary.json`. Product
commit `ae7be8828af72f2a58f20facfbfb0d2730070dbb`; remote `origin/card-campaign` matched that
SHA after the push.
