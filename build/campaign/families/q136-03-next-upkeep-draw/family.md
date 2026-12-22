# q136-03-next-upkeep-draw

Five instants whose shared typed shape is one simple printed rider plus a subjectless
`CreateDelayedTrigger(trigger: AtBeginningOfNextTurnUpkeep, effect: [Draw(count: 1)])`.

## Cards

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Blessed Wine | `8079007c-a07a-4d71-bb08-e1dd215297de` | `{1}{W}` | you gain 1 life |
| Feral Instinct | `f8f3fc11-25b4-4a23-9d79-f380a14f0420` | `{1}{G}` | target creature gets +1/+1 until end of turn |
| Fevered Strength | `52512d7a-9b1c-4475-80aa-c95f4efa1015` | `{2}{B}` | target creature gets +2/+0 until end of turn |
| Swift Maneuver | `d7b5fb4b-8f3c-4143-9fb0-2e2544612528` | `{1}{W}` | prevent the next 2 damage to any target |
| Updraft | `ff0d5cbe-99d3-4d3b-9a5b-80223fc18869` | `{1}{U}` | target creature gains flying until end of turn |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v136/families/q136-03-next-upkeep-draw/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**0 / 0 / 0 / 0 / 0**.

## Rulings

No card in this family has a pinned card-specific ruling. The printed delayed draw is governed by
CR 603.7a-b/d and the next turn's upkeep by CR 503.1.

## The stable typed shape

- One legacy spell-effect rider at index 0 (the only target group when targeted).
- `CreateDelayedTrigger(subject: None, ability: (trigger: AtBeginningOfNextTurnUpkeep,
  effect: [Draw(count: 1)]))` at index 1.

The delayed trigger is created by the spell's resolution, controlled by the spell's controller, and
fires at the beginning of the first turn that begins after creation, even if that is an opponent's
turn. A countered or rejected spell creates no trigger. The draw is not a replacement or an
optional choice.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Blessed Wine | a fixed one-life GainLife rider + Arcane Denial's next-upkeep Draw | one life; no target |
| Feral Instinct | Jump's creature-target grant shape | +1/+1 pump instead of flying |
| Fevered Strength | Jump's creature-target grant shape | +2/+0 pump instead of flying |
| Swift Maneuver | Withstand's exact `PreventNextDamage(amount: 3, AnyTarget)` | two points; delayed draw instead of the immediate draw |
| Updraft | Jump's exact flying grant | adds the delayed draw |

## Canaries and tests

- Simplest canary: **Blessed Wine** — one life immediately, then exactly one draw for the caster at
  the next turn's upkeep; the opponent does not draw.
- Hardest canary: **Swift Maneuver** — a two-point any-target prevention shield absorbs two of a
  three-damage Bolt, the 2/2 survives, and the delayed draw still happens.
- Feral Instinct and Updraft also prove the until-end-of-turn effect expires at cleanup before the
  draw; Fevered Strength proves the second pump value.
- The illegal path rejects a noncreature target and creates no delayed trigger.
- Tests: `tricerules-core/tests/scenario/q136_batch_a.rs` (family 03 scenarios) and
  `tricerules-cards/tests/q136_batch_a.rs` (identity, fingerprints, exact rider and delayed draw).

## Evidence

- Red with the fourteen queue-v136 RONs absent: scenario **0 passed / 14 failed**; registry
  **1 passed / 4 failed** (the fingerprint-only test passes without RONs; every card-dependent
  test fails) (`build/campaign/queue-v136/evidence/q136-red-scenario.log`, `q136-red-registry.log`).
- Green on the final bytes: scenario **14/14** (`q136-scenario-green.log`); registry **5/5**
  (`q136-registry-green.log`).
- Canaries: Blessed Wine (`q136-canary-03-simplest-blessed-wine.log`) and Swift Maneuver
  (`q136-canary-03-hardest-swift-maneuver.log`).
- Preparation: `build/verification-logs/prepare-card-batch-00f2f3ad-588b-43e7-b5a9-3a3793eaed65/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation` in the same preparation run
  (`build/verification-logs/card-evidence-74f1b271-8546-4b34-ae01-ac563cd94b2b/`).
- Presentation audit: `presentation-audit --check` exit 0, 0 unresolved or invalid nodes
  (`build/verification-logs/20261211-183525-018-Offline-card-author.log`).
- Metadata: first Refresh added exactly fourteen fingerprint rows and fourteen checklist flips,
  no unrelated drift (`build/verification-logs/card-data-0ea65705-9ef6-4050-a612-8a3824568059/`);
  the preparation Refresh confirmed no further drift
  (`build/verification-logs/card-data-f94a0372-2728-43ed-b20e-7649e0672c39/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-r1`, bundle SHA-256
`3592a17c364c77921a389724b34152c4ff798385e88bda58abce5bb5a308cd77`: **APPROVED for reviewed
semantics**, no blocking defects. Non-blocking nits fixed without another review: the family
record's Blessed Wine provenance wording and the self-identifying canary logs. No semantic or
expectation change was made, so no delta review is required.

## Batch

Queue-v136 consolidated full gate `verify-6acf61da-9d7a-493f-845d-a2238b561800`, exit 0:
**13,301 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v136 families
(14 cards). Product commit `0fe15a57b`; remote `0fe15a57b3d62accba0dc6277eb4b1cf0b0aea48`.

## MTG applicability

All five cards are Commander-legal. CR 603.7a-b/d (delayed triggered ability and controller), 503.1
(the next turn's upkeep), 121.1 (draw), 611.2a/514.2 (until-end-of-turn effects), 614.1a/615.1
(prevention), 702.9a-b (flying) and 115.1 (targets for the four targeted spells). Manual/GUI
acceptance is **N/A**; the delayed draw reuses the shipped Arcane Denial surface.
