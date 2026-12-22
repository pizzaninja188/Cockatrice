# q136-02-aura-return

Six Auras whose shared typed shape is `AuraAttach` plus one attached modifier and one
`WhenSelfDies → ReturnTriggeredCard(Graveyard, AbilitySource, Hand)` trigger. Each card has exactly
one independent printed rider; the return trigger is identical.

## Cards

| Card | Oracle ID | Cost | Rider | Return line |
|---|---|---|---|---|
| Rancor | `9d2d6479-531c-4ce1-b52b-00e36fa63b64` | `{G}` | +2/+0 and trample | line 3 |
| Brilliant Halo | `8f68f6d5-1953-4ccd-8af0-7d0a69139556` | `{1}{W}` | +1/+2 | line 3 |
| Aspect of Mongoose | `dcc55415-216e-4e18-83d6-43f301359f84` | `{1}{G}` | shroud | line 3 |
| Despondency | `a68ac1ba-f51e-446c-abf0-7a2bd4d65a8c` | `{1}{B}` | -2/-0 | line 3 |
| Fiery Mantle | `1b553ed4-12eb-4a53-8e1f-d47ec92b1d65` | `{1}{R}` | `{R}`: enchanted creature gets +1/+0 | line 3 |
| Launch | `9e3b373f-05f5-44df-9568-bd1f8039aa54` | `{1}{U}` | flying | line 3 |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v136/families/q136-02-aura-return/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 0 / 0 / 0 / 0 / 0**.

## Rulings

Rancor (2018-03-16): if the creature is an illegal target when Rancor tries to resolve, the Aura
spell does not enter the battlefield, so it is not put into a graveyard from the battlefield and the
return ability does not trigger. Exercised by the q136 fizzle scenario. The other five cards have no
pinned card-specific ruling.

## The stable typed shape

- `spell_effect: [AuraAttach()]`, with `types: ["Enchantment", "Aura"]`.
- One static `AttachedModifier` (Rancor, Brilliant Halo, Aspect of Mongoose, Despondency, Launch) or
  one activated attached pump (Fiery Mantle).
- `WhenSelfDies` with
  `ReturnTriggeredCard(from: [Graveyard], reference: AbilitySource, destination: Hand)`.

`WhenSelfDies` is the battlefield-to-graveyard event. It fires for destruction and for the
state-based cleanup of an unattached Aura (CR 603.6c, 704.5m). The return follows the exact card
incarnation and only while it is still in the graveyard (CR 400.7, 608.2b).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Rancor | Robe of Mirrors (attached keyword) + Mortus Strider (self-return) | +2/+0 and trample; `{G}` |
| Brilliant Halo | reviewed `AttachedModifier` + Mortus Strider | +1/+2; `{1}{W}` |
| Aspect of Mongoose | Robe of Mirrors' exact shroud grant + Mortus Strider | `{1}{G}` |
| Despondency | Torpor Dust's negative modifier + Mortus Strider | -2/-0; `{1}{B}` |
| Fiery Mantle | Firebreathing's exact activated pump + Mortus Strider | `{1}{R}` |
| Launch | Magefire Wings' attached flying grant + Mortus Strider | `{1}{U}` |

## Canaries and tests

- Simplest canary: **Launch** — attach and grant the printed flying rider.
- Hardest canary: **Fiery Mantle** — the exact `{R}` activated pump; its destruction return is
exercised by the return scenario.
- The static loop covers Rancor, Brilliant Halo, Aspect of Mongoose, Despondency and Launch.
- The return test covers destruction by Disenchant (Rancor and Fiery Mantle) and an Aura following
  its dying enchanted creature into the graveyard (Brilliant Halo). The Rancor fizzle scenario casts
  the Aura, removes its target before resolution, and asserts the spell is in the graveyard, never in
  hand, with no pending resolution.
- The illegal path rejects enchanting a land.
- Tests: `tricerules-core/tests/scenario/q136_batch_a.rs` (family 02 scenarios) and
  `tricerules-cards/tests/q136_batch_a.rs` (identity, fingerprints, exact rider and trigger).

## Evidence

- Red with the fourteen queue-v136 RONs absent: scenario **0 passed / 14 failed**; registry
  **1 passed / 4 failed** (the fingerprint-only test passes without RONs; every card-dependent
  test fails) (`build/campaign/queue-v136/evidence/q136-red-scenario.log`, `q136-red-registry.log`).
- Green on the final bytes: scenario **14/14** (`q136-scenario-green.log`); registry **5/5**
  (`q136-registry-green.log`).
- Canaries: Launch/static loop (`q136-canary-02-simplest-statics.log`) and Fiery Mantle
  (`q136-canary-02-hardest-fiery-mantle.log`).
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
`3592a17c364c77921a389724b34152c4ff798385e88bda58abce5bb5a308cd77`: **changes required,
evidence-only** (no product defect). Blocking evidence gaps: Fiery Mantle's full return effect was
not asserted, its exact `{R}` cost was not asserted, the pinned Rancor fizzle ruling was not
exercised, and the Fiery Mantle map overclaimed the pump test's scope. Fixed: the registry test now
asserts `AbilityCost::Mana("{R}")` and the full `ReturnTriggeredCard(Graveyard, AbilitySource,
Hand)` effect; the return scenario adds Fiery Mantle destruction; a new Rancor fizzle scenario casts
Rancor, removes its target before resolution, and asserts no return; the maps were narrowed and
extended. Round 2 delta review of `review-bundle-final`, bundle SHA-256
`8d05058a7587963f1a11f63d7da2edf0cba718586acea17abf022d7aa617436e`: **APPROVED**, no
blocking defects. Accepted evidence-only nits fixed without another review: the Fiery Mantle map
wording and the missing Shroud/Flying map references.

## Batch

Queue-v136 consolidated full gate `verify-6acf61da-9d7a-493f-845d-a2238b561800`, exit 0:
**13,301 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v136 families
(14 cards). Product commit `0fe15a57b`; remote `0fe15a57b3d62accba0dc6277eb4b1cf0b0aea48`.

## MTG applicability

All six cards are Commander-legal. CR 303.4a (Aura attach), 613.4c (attached P/T modifier), 613.1f
and 702.18 (shroud), 702.9a-b (flying), 702.19 (trample), 603.6c/603.10a (dies trigger from the
battlefield), 400.7/608.2b (exact return while still in the graveyard), 704.5m (unattached Aura
cleanup), 602.1/602.2 and 118.3 (Fiery Mantle's activation), and 611.2a/514.2 (until-end-of-turn
pump). Manual/GUI acceptance is **N/A**; all presentation nodes map to existing shipped shapes.
