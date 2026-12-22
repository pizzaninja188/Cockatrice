# q121-01-once-per-turn-pump

Three cards whose shared typed entry is one activated self-pump with the printed once-each-turn
limit. The activation cost is a printed parameter and stays explicit: one red mana, 1 life, 2 life.

## Cards

| Card | Oracle ID | Cost | Type | P/T | Activation | Pump |
|---|---|---|---|---|---|---|
| Blazing Rootwalla | `d43f5977-0532-4653-bc57-ce29f9a531c9` | `{R}` | Creature — Lizard | 1/1 | `{R}` | +2/+0; Madness `{0}` |
| Cutthroat Contender | `43192553-0db9-48ec-ae88-a2605a6608d8` | `{B}` | Creature — Vampire Warrior | 1/1 | Pay 1 life | +1/+0 |
| Putrid Leech | `16b723bc-aab9-40f2-8e1b-b9c2bd2af3bc` | `{B}{G}` | Creature — Zombie Leech | 2/2 | Pay 2 life | +2/+2 |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v121/families/01-once-per-turn-pump/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

One `ActivatedAbility` with `PumpTarget(subject: Source)` and
`ActivationLimit::PerTurn { max_activations: 1 }`.

- Blazing Rootwalla: Fire Drake / Spitting Drake for the `{R}` once-each-turn pump; Basking
  Rootwalla for the `Madness {0}` static. The pump delta and body differ; the analogue Drake pair
  also prints flying, which this card does not.
- Cutthroat Contender: Desolation Prowler with this card's printed one-life cost and +1/+0 delta.
- Putrid Leech: Desolation Prowler with this card's printed two-life cost and +2/+2 delta.

No new typed contract. The family deliberately does not merge these costs through normalization;
each card's RON carries its printed cost and delta.

## Rulings

Blazing Rootwalla has nine pinned rulings (2022-12-08, all madness). Disposition:

| Pinned ruling | Disposition |
|---|---|
| 1. A madness card discarded while a spell or ability is resolving moves immediately to exile; the madness trigger goes on the stack after that spell or ability finishes resolving | **SHARED PATH** — `q113_batch_a::q113_aura_pump_senseless_rage_casts_for_madness` discards and casts for madness through a resolving Mind Rot |
| 2. Madness works independently of why the card is discarded (cost, effect, cleanup), but the card cannot be discarded just because its controller wants to | **PARTIAL** — the q121 scenario exercises an activated-ability cost; the effect-discard side is shared with `q113`/`q73`, and cleanup is not separately exercised |
| 3. A spell cast for madness is put on the stack like any other spell, can be countered or copied, and a permanent resolves onto the battlefield | **PARTIAL** — `q121_pump_blazing_rootwalla_madness_casts_for_zero_off_turn` exercises stack placement and permanent resolution; counter/copy interactions are not separately exercised |
| 4. If the card was discarded to pay a cost, the madness trigger and spell resolve before the spell or ability whose cost was paid | **EXERCISED** by the same scenario: after the madness spell resolves, the Mad Prophet ability is still on the stack |
| 5. A discarded madness card counts as discarded even though it goes to exile; the cost remains paid and discard triggers still trigger | **PARTIAL** — the q121 scenario asserts the cost payment and exile; the discard-trigger leg is shared with `issue_289_ward_discard_exiles_a_madness_card_and_still_counts_it` |
| 6. Cards are discarded only from a player's hand | **N/A** — no family card discards from another zone |
| 7. The total cost uses the madness alternative; mana value uses the printed mana cost | **EXERCISED** by the same scenario (`{0}` paid; registry asserts mana value 1) |
| 8. Casting for madness ignores the card type's normal timing | **EXERCISED** by the same scenario (cast during the opponent's turn) |
| 9. Declining the madness cast is final; the card goes to the graveyard | **SHARED PATH** — `q73_madness_decline_is_final_and_puts_the_card_into_the_graveyard` and `issue_197_madness_creature_cast_ignores_normal_timing_and_decline_is_final` |

The first table row is ruling 1; the q121 scenario covers rulings 4, 7 and 8 directly and ruling 3 partially.

Cutthroat Contender and Putrid Leech have no pinned rulings.

## Canaries and tests

- Simplest canary: **Cutthroat Contender** — pay 1 life, pump +1/+0, second activation refused,
  limit resets on the next turn.
- Hardest canary: **Blazing Rootwalla** — red mana cost, +2/+0 pump, then discard-to-cost madness
  for `{0}` on the opponent's turn.
- Putrid Leech: printed 2-life cost and +2/+2.
- Blazing Rootwalla pump: green mana is rejected; the printed red cost is spent exactly.

Tests: `tricerules-core/tests/scenario/q121_batch_a.rs` (family 01) and
`tricerules-cards/tests/q121_batch_a.rs` (identity, fingerprints, typed shape).

## Evidence

- Intended red on final bytes with all ten queue-v121 RONs absent: **13/13 scenario tests failed**
  with `MissingCard` (`build/campaign/queue-v121/evidence/red-scenario-all-ron-absent.log`);
  **4/5 registry tests failed** (`red-registry-all-ron-absent.log`; the fingerprint table exists,
  so that one test passes while the definitions are absent).
- Green on the same bytes: scenario exit 0 (`green-scenario-final.log`), registry exit 0
  (`green-registry-final.log`).
- Focused Clippy with warnings denied: exit 0 (`clippy-focused.log`).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card_id>.json`; all ten maps
  validated by `check-card-evidence.ps1 -Preparation`.
- Presentation: Blazing Rootwalla lines 1 (activation) and 2 (madness); the other two cards line 1.
  `update-card-data.ps1 -Mode Refresh` added exactly ten fingerprint rows and ten checklist flips
  (`build/verification-logs/card-data-33edb881-a38e-4672-acd1-28e5e029b75a/`).

## MTG applicability

Commander-legal. CR 118.4/118.9 (paying life), 119.3 (life loss), 602.1a/602.2 (activation and
printed cost), 602.5b (once each turn), 611.2c/613.4c (pump), 514.2 (cleanup) and 702.35a-d
(madness) are exercised. No engine, schema, relay or client surface changed.

## Review and gate

- Round 1 on bundle `52e4eddccd30ebc883c0c9e8afbab423f8ab970e38fc012d5054a24b2273dbe4` approved with
  fixes. Two blocking findings: the ruling table was not an accurate disposition of all nine pinned
  madness rulings, and Blazing Rootwalla's second-activation rejection could pass because the red
  mana was already spent. Both were fixed: the table now covers all nine rows with explicit
  shared/partial/N-A labels, and the test refills `{R}` before the second activation and asserts the
  rejection is the once-each-turn limit (the mana is not spent). The scenario now also asserts the
  madness spell resolves while the exact Mad Prophet activated ability remains on the stack.
  Non-blocking CR, evidence-wording, analogue-wording, map-node and vacuous-assertion nits were
  corrected. The round-2 delta review left one evidence-only overclaim (ruling 3's counter/copy
  leg); it is now marked PARTIAL and accepted under the two-round policy with no semantic change.
- Round 2 delta review on bundle `a90bed45e25c2a61b512123fbc1d20d66542b436cc464506a9050c5164ac8c71` confirmed both blocking fixes and approved the card semantics; its one remaining evidence-only finding was fixed and accepted under the two-round policy.
- Final reviewed content is bundle `0baccebfa59734eb5ad0665edd1710adbd908ec8faa387837914251540d0213e` (`review-bundle-final`); the final evidence-only
  corrections after the round-2 approval changed no card semantics or test expectations.
- Batch gate: **PASS exit 0** — `verify-def0f206-35fd-43e1-b35c-1541c0d60475`, 13,007 tests passed / 0 failed / 1 ignored across
  21 suites, including CardData, the dependency boundary, all package format checks, all-target
  Clippy and the full Rust suite. One consolidated queue-v121 gate covers
  q121-01-once-per-turn-pump..q121-03-qualified-evasion.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
