# q139-03-tap-untap-cantrips

Three one-target cantrips whose shared typed shape is a state change on one chosen permanent
followed by `Draw(count: 1)`. Pressure Point and Refocus use the shipped `Tap`/`Untap` chosen
subject; Twitch reuses the shipped `TapOrUntap` resolution branch with the printed three permanent
classes.

## Cards

| Card | Oracle ID | Cost | Type | State change |
|---|---|---|---|---|
| Pressure Point | `d4bbdd0c-e578-49ed-b2f7-b1decb04ee87` | `{1}{W}` | Instant | Tap target creature |
| Refocus | `0101f891-e54c-43e5-86f3-263d95060fcd` | `{1}{U}` | Instant | Untap target creature |
| Twitch | `321fd970-a259-448d-bd98-e85e386174f9` | `{2}{U}` | Instant | Tap or untap target artifact, creature, or land |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v139/families/q139-03-tap-untap-cantrips/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 0 / 1**.

## Rulings

- **Pressure Point** (2020-09-25): an illegal target means the spell does not resolve and the
  controller does not draw; a legal target that is already tapped still lets the controller draw.
- **Twitch** (2010-03-01): an illegal target means the entire spell does not resolve and the
  controller does not draw.
- Refocus has no card-specific pinned ruling; the same stale-target and no-op branches follow from
  CR 608.2b and 701.26.

## The stable typed shape

1. Index 0: `Tap(subject: Chosen((kind: Creature)))`,
   `Untap(subject: Chosen((kind: Creature)))`, or
   `TapOrUntap(target: (kind: AnyPermanent, permanent_types: [Artifact, Creature, Land]))`.
2. Index 1: `Draw(count: 1)`.
3. The target group is `min: 1, max: 1`, `effect_indices: [0]`.

Twitch parks on the engine's generated Tap/Untap branch pair and resolves the draw only after the
choice. An illegal target removes the whole spell; a legal target that is already in the chosen
state is a no-op and still draws.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Pressure Point | Terashi's Cry's chosen-creature `Tap` + shipped `Draw` | one target, then draw |
| Refocus | Veterans' Reflexes' `Untap` + shipped `Draw` | one target, then draw |
| Twitch | Elite Interceptor // Rejoinder's `TapOrUntap` + shipped `Draw` | three permanent classes, one mana more |

## Canaries and tests

- Simplest canary: **Pressure Point** — taps the chosen creature and draws one.
- Hardest canary: **Twitch** — both branch choices on an artifact, a creature and a land, plus the
  declined-choice path, each drawing after the branch resolves.
- Additional scenarios prove the no-op draws, the stale-target fizzles for both Pressure Point and
  Refocus, Twitch's illegal-at-resolution ruling, and the rejected enchantment target.
- Tests: `tricerules-core/tests/scenario/q139_batch_a.rs` (seven family scenarios) and
  `tricerules-cards/tests/q139_batch_a.rs` (identity, exact shape and fingerprints).

## Evidence

- Red/green: the batch red log shows the missing RON path; the final 19/19 scenario and 5/5
  registry logs include this family (`build/campaign/queue-v139/evidence/`).
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-35c0a87e-022e-42fd-aff9-11a3269afd4a/`).
- Metadata Refresh added exactly eleven fingerprint rows and eleven checklist flips
  (`build/verification-logs/card-data-bbf83bc7-497d-4d09-ad2e-3bfe3908ffca/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-q139-03-tap-untap-cantrips` (bundle
SHA-256 `546fe50255c9a749898619a89bea09d47c0190cc0aa0990c9b211673dce26a97`): approved for reviewed
semantics, with six required evidence gaps around Twitch's draw-after-branch, decline, no-op and
illegal-at-resolution paths, Refocus's stale-target path, and the corresponding map fixtures.
Round 2 delta review of frozen bundle `review-bundle-q139-03-delta` (bundle SHA-256
`200c03631c51b7801fc6f8ba596406bf8b3e9425f70f9a0bc67d45893dee352f`): **APPROVED**, all six gaps
closed, no blocking defects. Accepted non-blocking nits fixed without another review: the family
record now cites 19/19 scenarios and the current map-check run, and the Twitch branch fixture text
mentions the asserted draw/no-op behavior. No card RON changed in the delta.

## Batch

Queue-v139 consolidated full gate `verify-655885ae-ef99-4978-b059-53e595298b7a`, exit 0:
**13,369 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v139 families
(11 cards; `q139-01-graveyard-exile-spells`..`q139-03-tap-untap-cantrips`). Product commit
`3f33e0032`; remote `3f33e0032e5f3a3ddc12d73393dadcf45d683142`. The gate ran on the unchanged
reviewed tree after the round-1 review and the family-03 evidence-only delta review.

## MTG applicability

All three cards are Commander-legal. CR 115.1/601.2c (one target), 121.1 (draw), 608.2b (stale
targets) and 701.26 (tap and untap), plus the shipped `TapOrUntap` branch. Manual/GUI acceptance is
**N/A**; the cards reuse the shipped tap, untap and branch prompts.
