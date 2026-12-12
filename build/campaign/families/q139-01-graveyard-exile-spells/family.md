# q139-01-graveyard-exile-spells

Five instants whose shared typed shape is one targeted
`MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile)` plus a shipped rider. The move
is exactly Glorious Decay's reviewed exile effect; the riders are the shipped flashback alternative
cost, immediate draw, cycling hand ability and subjectless next-upkeep draw.

## Cards

| Card | Oracle ID | Cost | Type | Rider |
|---|---|---|---|---|
| Coffin Purge | `9db5aa54-3deb-45ee-82a2-e88a4367c6d9` | `{B}` | Instant | Flashback `{B}` |
| Cremate | `c6a2e410-b182-48d1-aeb2-bc8de27e9cd2` | `{B}` | Instant | Draw a card |
| Fade from Memory | `7c943883-06af-45a4-b5ed-b4564835dbb0` | `{B}` | Instant | Cycling `{B}` |
| Headstone | `cbf767d4-9be4-417a-bbf7-0c72ede727b4` | `{1}{B}` | Instant | Draw at the next turn's upkeep |
| Purify the Grave | `1dafc03b-6c45-4f28-8a1f-b4f1044adc97` | `{W}` | Instant | Flashback `{W}` |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v139/families/q139-01-graveyard-exile-spells/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**6 / 2 / 1 / 0 / 8**.

## Rulings

- **Cremate** (2012-10-01): the target card must still be in the graveyard when the spell resolves;
  if it left, the spell does not resolve and the controller does not draw. This is the ordinary
  CR 608.2b stale-sole-target path.
- **Coffin Purge / Purify the Grave** (2021-03-19): flashback is an alternative cost; the spell is
  exiled instead of being put anywhere else as it leaves the stack; normal timing still applies.
- **Fade from Memory** (2008-10-01): cycling is an activated ability; it is not a spell.
- **Headstone** has no card-specific pinned ruling.
- Casting a flashback spell from the graveyard is exercised through the ordinary graveyard cast
  permission, not a new zone contract.

## The stable typed shape

1. Index 0: `MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile)` on one chosen
   card in any graveyard. The target group is `min: 1, max: 1`, `effect_indices: [0]`.
2. Index 1, when printed: `Draw(count: 1)` or
   `CreateDelayedTrigger(subject: None, ability: (trigger: AtBeginningOfNextTurnUpkeep,
   effect: [Draw(count: 1)]))`.
3. Flashback is `flashback_cost: Some("{B}")` / `Some("{W}")`; cycling is a hand-zone activated
   ability with `Mana("{B}")` and `DiscardSelf`, drawing one on resolution.

A stale target removes the whole spell; the draw and delayed trigger are never created. A rejected
cast spends no mana and leaves the card in hand.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Coffin Purge | Ghost Vacuum's targeted graveyard exile + Bump in the Night's flashback | spell rather than ability; `{B}` flashback |
| Cremate | Glorious Decay's exile-then-draw mode | non-modal, `{B}` |
| Fade from Memory | Ghost Vacuum's exile + Angelsong's cycling | cycling cost `{B}`, no other rider |
| Headstone | Ghost Vacuum's exile + Flare's delayed draw | no immediate draw |
| Purify the Grave | Coffin Purge's shape | white card and white flashback |

## Canaries and tests

- Simplest canary: **Cremate** — exiles exactly the chosen graveyard card and draws one.
- Hardest canary: **Fade from Memory** — cast for exile, then cycle for the hand-zone activated
  ability; both paths draw only when the printed rider says so.
- Headstone proves the delayed draw, Coffin Purge and Purify the Grave prove flashback self-exile,
  and the stale/non-graveyard scenarios prove the illegal paths.
- Tests: `tricerules-core/tests/scenario/q139_batch_a.rs` (seven family scenarios) and
  `tricerules-cards/tests/q139_batch_a.rs` (identity, exact shape and fingerprint).

## Evidence

- Red with the family RONs absent: the canary fails at `missing card data cremate` (exit 101),
  `build/campaign/queue-v139/evidence/q139-red.log`.
- Green: 19/19 batch scenarios (`q139-scenario-green.log`) and 5/5 registry tests
  (`q139-registry-green.log`).
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-35c0a87e-022e-42fd-aff9-11a3269afd4a/`).
- Metadata Refresh added exactly eleven fingerprint rows and eleven checklist flips
  (`build/verification-logs/card-data-bbf83bc7-497d-4d09-ad2e-3bfe3908ffca/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q139-01-graveyard-exile-spells`
(bundle SHA-256 `91e6cc2a78d9805aee2b9b301cb5843f3ee6cac2fdaf57ec82f1a4bbe5f5715d`):
**APPROVED**, no blocking correctness defects and no missing semantic evidence. Accepted
non-blocking nits fixed without another review: the family record now says seven family scenarios
rather than six, and the scenario comment no longer says Fade from Memory defers its draw (its draw
comes from the separate cycling ability). No card semantics or test expectations changed by those
corrections.

## Batch

Queue-v139 consolidated full gate `verify-655885ae-ef99-4978-b059-53e595298b7a`, exit 0:
**13,369 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v139 families
(11 cards; `q139-01-graveyard-exile-spells`..`q139-03-tap-untap-cantrips`). Product commit
`3f33e0032`; remote `3f33e0032e5f3a3ddc12d73393dadcf45d683142`. The gate ran on the unchanged
reviewed tree after the round-1 review and the family-03 evidence-only delta review.

## MTG applicability

All five cards are Commander-legal. CR 115.1/601.2c (one graveyard-card target), 121.1 (draw),
406.2/701.7b (exile), 503.1 (the next upkeep), 603.7a-b/d (delayed triggers), 608.2b (stale
targets), 702.29a-b (cycling) and 702.34a-b (flashback). Manual/GUI acceptance is **N/A**; the
cards reuse the shipped graveyard-exile, draw, cycling and flashback prompts.
