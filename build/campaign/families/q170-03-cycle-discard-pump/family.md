# q170-03-cycle-discard-pump (4 cards)

## Selection

Queue-v170 family 3, four cards. The stable typed shape is one triggered ability `triggered_01`
with `trigger: WheneverPlayerDiscardsCard()` (controller-relative default) and
`effect: [PumpTarget(power: 1|2, toughness: 0|1, subject: Source)]`, plus printed `Menace` on
Flameblade Adept and `Flying` on Shadowstorm Vizier. Shipped analogues: Monument to Endurance and
Megrim/Currency Converter's `WheneverPlayerDiscardsCard` trigger, shipped self `PumpTarget`
activated/trigger abilities, and shipped Menace/Flying cards. No new typed contract. The pinned
2017-04-18 rulings confirm that cycling is discarding and that "Whenever you cycle or discard a
card" is functionally identical to "Whenever you discard a card," while triggering only once when
a card is cycled.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v170/revalidation.tsv` (all `PASS`). All four were near-miss rows whose missing printed
line was the discard-triggered self pump.

## Exact cards

| Oracle ID | Card | Mana | Type line | Power/Toughness | Oracle text |
|---|---|---|---|---|---|
| b1c721e6-d0b1-4443-937d-89f7c3a459e6 | Flameblade Adept | {R} | Creature — Jackal Warrior | 1/2 | Menace / Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn. |
| 8fe1e619-f827-43f5-acaf-3b79aa671d1d | Grisly Survivor | {2}{B} | Creature — Minotaur Warrior | 2/3 | Whenever you cycle or discard a card, this creature gets +2/+0 until end of turn. |
| 90ea758d-3783-47a5-bb18-9ff9377113fb | Hekma Sentinels | {2}{U} | Creature — Human Cleric | 2/3 | Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn. |
| b3e5b559-660c-4e14-9209-29efc07d3563 | Shadowstorm Vizier | {U}{B} | Creature — Human Cleric | 1/3 | Flying / Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn. |

Exact source/rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v170/families/q170-03-cycle-discard-pump/`, copied from the pinned bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43cb32232af9138404e27524ce6` and pinned rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned ruling counts:
4 each for Flameblade Adept, Grisly Survivor, Hekma Sentinels and Shadowstorm Vizier.

## Rulings and rules

Governing CR concepts: CR 603.2 (triggered abilities), CR 701.9 (discard), CR 702.29a-b (cycling
is an activated ability that discards the card as a cost), CR 611.2a/613.4c/514.2 (until-end-of-
turn layer-7c pump expires at cleanup), CR 702.111 (Menace) and CR 702.9a-b (Flying). All four
cards share the four pinned 2017-04-18 rulings:

- "Some cards have an ability that triggers whenever you cycle any card. These triggered abilities
  resolve before you draw from the cycling ability." **EXERCISED** by the simplest canary
  (`q170_canary_simplest_hekma_sentinels_pumps_on_cycle_before_draw`): after activating Angelsong's
  `{2}` cycling ability, the pump trigger is on the stack above the cycling ability and the drawn
  card is still in the library; resolving the stack draws the card and applies the pump.
- "An ability that triggers whenever you 'cycle or discard' a card triggers only once if you cycle
  a card. The ability 'Whenever you discard a card' is functionally identical to this ability;
  cycling is mentioned for clarity." **EXERCISED** by the stacked-trigger-count assertion in the
  simplest canary and in the cohort loop (exactly one triggered pump per cycled card), while
  Careful Study discarding two cards creates two triggers and applies the pump twice.
- "If a player discards a card during their cleanup step due to having too many cards in hand, any
  appropriate abilities that trigger on discarding that card trigger. If this happens, those
  triggered abilities are put onto the stack and players receive priority in that cleanup step..."
  **EXERCISED** by `q170_cleanup_step_discard_still_triggers_the_pump`: Hekma Sentinels triggers
  from the cleanup discard, its trigger is placed on the stack during cleanup, and resolves to
  3/4 during cleanup.
- "An ability that triggers whenever you discard a card doesn't give you permission to discard
  cards. You'll need another effect that instructs or allows you to discard them." **N/A**: the
  printed card has no discard permission and only modifies itself on actual discard/cycle events;
  scenarios always use a separate effect (cycling cost or Careful Study/Thrill of Possibility) to
  cause the discard.

Additional scope checks: only the controller's discard triggers; an opponent's Thrill of
Possibility discard leaves the controller's Hekma Sentinels at 2/3; all four cards keep their
printed bodies and keywords (Menace/Flying) and expire their pumps at cleanup.

## The stable typed shape

Each face has one triggered ability `triggered_01` with `trigger: WheneverPlayerDiscardsCard {
player: Controller, filter: None }`, no targeting, not optional (`may: false`), and
`effect: [PumpTarget { power, toughness, scale: None, subject: EffectSubject::Source }]` at
`+1/+0` (Flameblade Adept), `+2/+0` (Grisly Survivor), `+1/+1` (Hekma Sentinels) or `+1/+1`
(Shadowstorm Vizier). Presentation line indices: Flameblade Adept line 1 is `keywords: [Menace]`
and line 2 is the trigger; Grisly Survivor and Hekma Sentinels map line 1 to the trigger;
Shadowstorm Vizier maps line 1 to `keywords: [Flying]` and line 2 to the trigger. No card has
spell effects, static abilities, activated abilities, targeting, protections or evasions.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Flameblade Adept | Monument to Endurance discard trigger + shipped self `PumpTarget` + Menace | Red Jackal Warrior 1/2 at `{R}`; +1/+0; Menace |
| Grisly Survivor | Monument to Endurance discard trigger + shipped self `PumpTarget` | Black Minotaur Warrior 2/3 at `{2}{B}`; +2/+0 |
| Hekma Sentinels | Monument to Endurance discard trigger + shipped self `PumpTarget` | Blue Human Cleric 2/3 at `{2}{U}`; +1/+1 |
| Shadowstorm Vizier | Monument to Endurance discard trigger + shipped self `PumpTarget` + Flying | Blue/black Human Cleric 1/3 at `{U}{B}`; Flying; +1/+1 |

## Canaries and tests

- Simplest canary: **Hekma Sentinels** — casts for `{2}{U}` as 2/3, cycles Angelsong for `{2}`,
  triggers once above the cycling ability before the draw, resolves +1/+1 to 3/4, and returns to
  2/3 at cleanup.
- Hardest canary: **Flameblade Adept** — casts for `{R}` with Menace, triggers once for +1/+0 on
  cycling, and triggers twice (+2/+0 total) when Careful Study discards two cards.
- Remaining cards: **Grisly Survivor** (+2/+0) and **Shadowstorm Vizier** (Flying, +1/+1), plus
  shared tests for cycle/discard pumps, two-card discards, opponent discard exclusion and
  cleanup-step discard.
- `scenario q170_batch_a::q170_canary_simplest_hekma_sentinels_pumps_on_cycle_before_draw`
- `scenario q170_batch_a::q170_canary_hardest_flameblade_adept_menace_cycle_and_discard`
- `scenario q170_batch_a::q170_cycle_discard_cards_match_printed_pumps_and_keywords`
- `scenario q170_batch_a::q170_cycle_or_discard_triggers_once_per_card_and_ignores_opponents`
- `scenario q170_batch_a::q170_cleanup_step_discard_still_triggers_the_pump`
- `mechanic_registry::q170_batch_a::q170_cycle_discard_pump_matches_printed_shape`
- `mechanic_registry::q170_batch_a::q170_batch_identities_match_the_pinned_bulk`
- `mechanic_registry::q170_batch_a::q170_cards_fingerprint_match_pinned_oracle_text`

## Focused evidence

- Focused canary red (`../../queue-v170/evidence/q170-red-canaries.log`, exit 101): all six
  simplest/hardest canary tests failed with `MissingCard` before any q170 definition existed; the
  two q170-03 canaries failed with `MissingCard("hekma_sentinels")` /
  `MissingCard("flameblade_adept")`. Focused canary green on the six definition bytes
  (`q170-green-canaries.log`): **6/6**.
- Final test-byte focused red (`../../queue-v170/evidence/q170-red-final-scenario.log`, exit 101):
  all twelve q170 definitions temporarily absent and restored byte-identically (SHA-256 checked);
  15 of 17 scenario tests failed with `MissingCard` or the dev-move registry lookup. The two
  passing tests are the illegal-payment/kicker rejection tests whose `is_err()` also accepts
  `MissingCard`. Final green: scenario **17/17** (`q170-green-scenario.log`) and registry **5/5**
  (`q170-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 22 exact focused tests, authoring lint with
  `-D warnings`, 12 direct-RON review maps with executable test references, and idempotent
  metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside
  `evidence-preparation.log`): 12 fingerprint rows and 12 checklist flips; no unrelated
  fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 12 maps (`map-evidence-subset.log`).

## Presentation, privacy, targets and choices

Flameblade Adept maps line 1 to `keywords` (`Menace`) and line 2 to the trigger; Grisly Survivor
and Hekma Sentinels map line 1 to the trigger; Shadowstorm Vizier maps line 1 to `keywords`
(`Flying`) and line 2 to the trigger. The trigger observes the controller's discard events and
pumps only its own source; it has no targets, modes or hidden choices. No hidden-information
surface changed beyond existing shared discard handling; manual/GUI acceptance is **N/A**.

## MTG applicability

Commander-legal normal single-face cards. CR 603.2, 701.9, 702.29a-b, 611.2a, 613.4c, 514.2,
702.111 and 702.9a-b. No production engine, protobuf, relay or client change.

## Review and gate

Round 1 (frozen bundle `round1-review-bundle-q170-03-cycle-discard-pump`, SHA-256
`ad82d5ca2f7bfab6b3f8c81f00fab7fccc06e71eef7ffdb6cb355e532ee35fc5`): **APPROVED for reviewed
semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
(deferred): the two-card discard scenario checks the doubled final pump without separately
asserting two triggered stack entries before resolution, and the cleanup-discard scenario does not
reassert `turn_step == Cleanup` after resolving the trigger; the single-effect typed shape,
pre-resolution cleanup assertions and other trigger-count checks still cover the behavior. No
semantic, test-expectation or map-coverage rework; no delta review required.

Batch gate `verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate covering
`q170-01-kicked-entry-counters`..`q170-03-cycle-discard-pump` (12 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite. **14,002 passed /
0 failed / 1 ignored across 21 suites** (13,980 baseline plus 22 new q170 tests: 17 scenario, 5
registry). Logs: `build/campaign/queue-v170/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c/summary.json`. Product
commit `45c5c4d1877f98cddebbab040d2d7d0c080e1960`; remote `origin/card-campaign` matched
`45c5c4d1877f98cddebbab040d2d7d0c080e1960` after the push. Manual/GUI acceptance is **N/A**: no
interactive, networking, privacy or physical-identity surface changed.
