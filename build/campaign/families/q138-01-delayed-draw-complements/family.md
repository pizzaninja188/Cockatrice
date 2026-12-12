# q138-01-delayed-draw-complements

Four instants whose shared typed shape is one printed rider followed by a subjectless
`CreateDelayedTrigger(trigger: AtBeginningOfNextTurnUpkeep, effect: [Draw(count: 1)])`. The
delayed-draw half is exactly the reviewed v136-03 shape; each rider is an independently shipped
typed effect.

Bone Harvest was ejected from this family after independent review: its 2004-10-04 ruling requires
revealing which cards go on top without revealing their order, and the shipped
`MoveGraveyardCards(destination: LibraryTop)` places cards in public target order with a public
per-card move log. That missing hidden-order contract is recorded in `blocked.tsv` under issue #553;
the remaining four cards are unaffected.

## Cards

| Card | Oracle ID | Cost | Type | Rider |
|---|---|---|---|---|
| Flare | `ff8fae94-3a34-4bc6-aaa2-7ab7d2e2d0dd` | `{2}{R}` | Instant | deals 1 damage to any target |
| Force Void | `469bdca3-d373-4420-9266-921b6605f327` | `{2}{U}` | Instant | counter target spell unless its controller pays `{1}` |
| Heal | `013c42a4-d555-46c9-9d57-b50d6b59ae9e` | `{W}` | Instant | prevent the next 1 damage that would be dealt to any target this turn |
| Mystic Melting | `850fe8ad-f6b8-4d01-a94b-2b69adc3d8f0` | `{3}{G}` | Instant | destroy target artifact or enchantment |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v138/families/q138-01-delayed-draw-complements/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**0 / 0 / 1 / 0**.

## Rulings

- **Heal** (2009-10-01): you draw at the beginning of the next turn's upkeep regardless of whether
  1 damage was actually prevented. The delayed trigger is created by resolution independently of the
  prevention shield.
- Flare, Force Void and Mystic Melting have no card-specific pinned ruling. The soft-counter
  payment is optional per CR 118.12/118.12a; a stale sole target removes the whole spell per CR
  608.2b, so no delayed trigger is created.
- Bone Harvest's ruling is dispositioned with the ejection above and issue #553.

## The stable typed shape

1. Index 0: the rider's existing typed effect.
2. Index 1: `CreateDelayedTrigger(subject: None, ability: (trigger: AtBeginningOfNextTurnUpkeep,
   effect: [Draw(count: 1)]))`.

The delayed trigger is controlled by the spell's controller and fires at the beginning of the first
turn that begins after creation, even if that is an opponent's turn. A countered or rejected spell
creates no trigger. The draw is not a replacement or an optional choice. Targeted riders own the
only target group at effect index 0; Force Void's counter owns its stack-spell target without a
face-level `targeting` block.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Flare | Ember Shot's any-target damage + draw | one damage; the draw is delayed to the next upkeep |
| Force Void | Convolute's soft counter at `{1}` | adds the subjectless next-upkeep draw |
| Heal | Swift Maneuver's any-target prevention + delayed draw | one point of prevention instead of two |
| Mystic Melting | Aura Blast's artifact-or-enchantment destruction | the draw is delayed to the next upkeep |

## Canaries and tests

- Simplest canary: **Flare** — one damage to a chosen player, then exactly one draw for the caster
  at the next turn's upkeep.
- Hardest canary: **Force Void** — a Bolt on the stack, the `{1}` payment declined and paid in two
  scenarios, the counter resolving correctly, and the delayed draw happening either way.
- Heal proves both prevention branches, including no damage prevented; Mystic Melting proves both
  permanent classes; the illegal-target scenario proves a rejected cast creates no delayed trigger.
- Tests: `tricerules-core/tests/scenario/q138_batch_a.rs` (eight family scenarios) and
  `tricerules-cards/tests/q138_batch_a.rs` (identity, exact shape and fingerprint).

## Evidence

- Red with the family RONs absent: the family scenarios fail at `MissingCard(...)`
  (`build/campaign/queue-v138/evidence/q138-red.log`, which also contains the later-ejected Bone
  Harvest cases).
- Green: eight family scenarios pass, with the batch total 21/21 after the ejection
  (`build/campaign/queue-v138/evidence/q138-scenario-green.log`); registry 5/5
  (`build/campaign/queue-v138/evidence/q138-registry-green.log`).
- Preparation: `build/verification-logs/prepare-card-batch-bbe8385c-8bfa-4c76-9616-ba123723a2f1/`
  is the post-ejection ten-card run (format, canonical IDs, conformance, 26 focused tests,
  authoring lint, all-map batch and metadata Refresh).
- Review maps validated by `check-card-evidence.ps1 -Preparation` on the ten-map selection
  (`build/verification-logs/card-evidence-b2266723-792e-46d0-a757-af376b4c249a/`).
- Metadata: the first Refresh added eleven fingerprint rows and eleven checklist flips before the
  ejection; after removing Bone Harvest the preparation Refresh left exactly ten of each
  (`build/verification-logs/card-data-95df09b3-fc66-4dec-86ad-5cb815315cc3/`).

## Review

Round 1 independent review of frozen bundle
`review-bundle-q138-01-delayed-draw-complements` (bundle SHA-256
`9b5e00de43db880bf682978322c393086501fe3ea4fb000a2fb39800098cadfa`) found one blocking defect:
Bone Harvest's hidden top-of-library order is not representable by the shipped `LibraryTop`
primitive (issue #553). The card was ejected; the four remaining cards were not changed. Round 2
delta review of frozen bundle `review-bundle-q138-01-delta` (bundle SHA-256
`c50685ef2a18853e2e2cc3e45250a78de188748d09670000584e2e2bbd35d2d9`): **APPROVED**, no blocking
defects. Accepted non-blocking nits fixed without another review: stale Bone Harvest mentions in the
two test-module headers and an imprecise preparation-evidence pointer in this record. No card
semantics or test expectations changed.

## Batch

Queue-v138 consolidated full gate `verify-77954d72-a029-4b01-aa17-85396914fe42`, exit 0:
**13,345 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v138 families
(10 cards). Product commit `655d9700e`; remote `655d9700eb838e0215eb6565cc10c675ba7f4855`. The
batch gate ran after the Bone Harvest ejection and the accepted evidence-only corrections; the
family records and status update are in the following delivery-record commit.

## MTG applicability

All four cards are Commander-legal. CR 115.1/601.2c (targets), 118.12/118.12a (optional soft-counter
payment), 120.3 (damage), 121.1 (draw), 603.7a-b/d (delayed triggered ability and its controller),
608.2b (stale targets), 614.1a/615.1 (prevention) and 503.1 (the next upkeep). Manual/GUI acceptance
is **N/A**; the cards reuse the shipped damage, counter, prevention, destroy and delayed-draw
prompts.
