# q136-01-etb-return-permanent

Three creature cards whose shared typed shape is one `WhenSelfEntersBattlefield` trigger with the
Azorius Chancery choose-and-return program, widened from `Creature` to `AnyPermanent`: choose one
permanent you control during resolution, then return that exact permanent to its owner's hand. The
only other printed clause in the family is Flying on two members.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Dream Stalker | `6e67551b-1f6e-4ef4-9baf-520607b8cb61` | `{1}{U}` | Creature — Illusion 1/5 | Enters: return a permanent you control |
| Emancipation Angel | `3834d3b0-9b66-465a-a8dc-22875a819fd9` | `{1}{W}{W}` | Creature — Angel 3/3 | Flying; enters: return a permanent you control |
| Kor Skyfisher | `054a0193-861e-4644-ab0a-8aa33407abc8` | `{1}{W}` | Creature — Kor Soldier 2/3 | Flying; enters: return a permanent you control |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v136/families/q136-01-etb-return-permanent/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**2 / 2 / 2**.

## Rulings

- Dream Stalker (2021-03-19): the ability does not target, no player may act between choosing and
  returning, and the Stalker may return itself.
- Emancipation Angel (2018-12-07): the permanent is chosen as the ability resolves, no player may
  act in between, and the Angel may return itself.
- Kor Skyfisher (2017-03-14): the ability does not target, the choice is made on resolution, and the
  Skyfisher may return itself.

## The stable typed shape

All three use the reviewed two-instruction program from Azorius Chancery and queue-v135's
ETB-bounce family:

1. `ChoosePermanents(filter: (kind: AnyPermanent, controller: You), min: 1, max: 1)`.
2. `ReturnToOwnersHand(subject: PreviousEffectObject)`.

The trigger is mandatory, the source is a legal choice, and the choice is not a target (CR 115.1d,
608.2c-d). A returned permanent is a new object (CR 400.7).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Dream Stalker | Azorius Chancery / v135 ETB-bounce program | any permanent instead of a creature/land; 1/5 Illusion for `{1}{U}`; no keyword |
| Emancipation Angel | the same program + `Keyword::Flying` | any permanent; 3/3 Angel for `{1}{W}{W}` |
| Kor Skyfisher | the same program + `Keyword::Flying` | any permanent; 2/3 Kor Soldier for `{1}{W}` |

## Canaries and tests

- Simplest canary: **Dream Stalker** — a chosen own creature is returned, an opponent's permanent is
  never offered, an empty selection is rejected, and the Stalker remains.
- Hardest canary: **Kor Skyfisher** — the same program with Flying and a noncreature permanent
  choice.
- Emancipation Angel proves the source itself is the mandatory choice when it is alone.
- Tests: `tricerules-core/tests/scenario/q136_batch_a.rs` (family 01 scenarios) and
  `tricerules-cards/tests/q136_batch_a.rs` (identity, fingerprint and exact program).

## Evidence

- Red with the fourteen queue-v136 RONs absent: scenario **0 passed / 14 failed**; registry
  **1 passed / 4 failed** (the fingerprint-only test passes without RONs; every card-dependent
  test fails) (`build/campaign/queue-v136/evidence/q136-red-scenario.log`, `q136-red-registry.log`).
- Green on the final bytes: scenario **14/14** (`q136-scenario-green.log`); registry **5/5**
  (`q136-registry-green.log`).
- Canaries: Dream Stalker (`q136-canary-01-simplest-dream-stalker.log`) and Kor Skyfisher
  (`q136-canary-01-hardest-kor-skyfisher.log`).
- Preparation (formatting, canonical IDs, conformance, exact tests, authoring lint, map batch and
  metadata refresh): `build/verification-logs/prepare-card-batch-00f2f3ad-588b-43e7-b5a9-3a3793eaed65/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation` in the same preparation run
  (`build/verification-logs/card-evidence-74f1b271-8546-4b34-ae01-ac563cd94b2b/`).
- Presentation audit: `presentation-audit --check` exit 0, 0 unresolved or invalid nodes
  (`build/verification-logs/20261211-183525-018-Offline-card-author.log`).
- Metadata: first Refresh added exactly fourteen fingerprint rows and fourteen checklist flips for
  the batch, no unrelated drift (`build/verification-logs/card-data-0ea65705-9ef6-4050-a612-8a3824568059/`);
  the preparation Refresh confirmed no further drift
  (`build/verification-logs/card-data-f94a0372-2728-43ed-b20e-7649e0672c39/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-r1`, bundle SHA-256
`3592a17c364c77921a389724b34152c4ff798385e88bda58abce5bb5a308cd77`: **APPROVED for reviewed
semantics with one evidence gap** (no product defect). The chosen-object identity was not
distinguished from the first candidate: the Skyfisher scenario injected the Relic first, so a test
that always returned `candidate_object_ids[0]` would also pass. Fixed by entering the Skyfisher
first, asserting it is the first candidate, and choosing the later Relic. Round 2 delta review of `review-bundle-final`, bundle SHA-256
`8d05058a7587963f1a11f63d7da2edf0cba718586acea17abf022d7aa617436e`: **APPROVED**, no
blocking defects; the ordering assertion is a deliberate fixture invariant.

## Batch

Queue-v136 consolidated full gate `verify-6acf61da-9d7a-493f-845d-a2238b561800`, exit 0:
**13,301 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v136 families
(14 cards). Product commit `0fe15a57b`; remote `0fe15a57b3d62accba0dc6277eb4b1cf0b0aea48`.

## MTG applicability

All three cards are Commander-legal. CR 115.1d and 608.2c-d (resolution choice, not a target),
603.6a (enters trigger), 400.7 (zone-change identity) and 702.9a-b (flying). Manual/GUI acceptance
is **N/A**; the family reuses the shipped choose-and-return surface.
