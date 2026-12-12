# q137-03-dies-mass-pump

Three creature cards whose shared typed shape is one `WhenSelfDies` trigger with
`PumpAll(filter: (), power: -N, toughness: -N)` until end of turn. Two members print Flying;
Plague Dogs adds one independent activated sacrifice-draw ability.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Death's-Head Buzzard | `0dd73855-6a7a-4eb4-80e0-1509f9397e5a` | `{1}{B}{B}` | Creature — Bird 2/1 | Flying; dies: all creatures get -1/-1 |
| Havoc Demon | `246d7f6b-7ffa-46dc-b5cb-6959f47a7dc3` | `{5}{B}{B}` | Creature — Demon 5/5 | Flying; dies: all creatures get -5/-5 |
| Plague Dogs | `a7cc69fd-0c67-44fc-be9d-d8f5b1bd54f5` | `{4}{B}` | Creature — Phyrexian Zombie Dog 3/3 | Dies: all creatures get -1/-1; `{2}`, sacrifice: draw a card |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v137/families/q137-03-dies-mass-pump/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 1 / 0**.

## Rulings

- Death's-Head Buzzard (2018-03-16): only creatures on the battlefield when the ability resolves
  are affected; creatures entering later in the turn are not.
- Havoc Demon (2016-06-08): all creatures on the battlefield when the ability resolves are
  affected; ones that enter later in the turn, or become creatures later, are not.

## The stable typed shape

Infest's reviewed mass shrink with the event changed to `WhenSelfDies`:

- `trigger: WhenSelfDies`
- `effect: [PumpAll(filter: (), power: -N, toughness: -N)]`
- no target group and no optional choice.

The affected set is fixed as the ability resolves (CR 611.2c); the modifier applies in layer 7c
and ends at cleanup (CR 613.4c, 514.2). Plague Dogs' second ability is Brass Secretary's exact
`costs: [Mana("{2}"), SacrificeSelf]; effect: [Draw(count: 1)]`.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Death's-Head Buzzard | Infest mass shrink on a dies trigger | -1/-1; 2/1 Bird for `{1}{B}{B}` with Flying |
| Havoc Demon | the same shrink on a dies trigger | -5/-5; 5/5 Demon for `{5}{B}{B}` with Flying |
| Plague Dogs | the same -1/-1 trigger + Brass Secretary sacrifice-draw | 3/3 Phyrexian Zombie Dog for `{4}{B}`; no keyword |

## Canaries and tests

- Simplest canary: **Death's-Head Buzzard** — every creature on the battlefield at resolution gets
  -1/-1, a 1/1 dies, and a creature entering later in the turn is unaffected.
- Hardest canary: **Plague Dogs** — the same shrink plus the independent `{2}` sacrifice-draw, and
  the printed body.
- Havoc Demon proves the -5/-5 magnitude on a surviving 6/6 and a dying 5/5.
- Tests: `tricerules-core/tests/scenario/q137_batch_a.rs` (three family scenarios) and
  `tricerules-cards/tests/q137_batch_a.rs` (identity, fingerprint and exact program).

## Evidence

- Red with the family RONs absent: the canary/replication runs fail at `MissingCard(...)`
  (`build/campaign/queue-v137/evidence/q137-canary-03-*.log`).
- Green: three family scenarios pass (`q137-scenario-green.log`); registry identity and exact
  shape pass, with the fingerprint rows supplied by Refresh (`q137-registry-green.log`).
- Preparation: `build/verification-logs/prepare-card-batch-9b93c5b3-b407-423a-b89c-4c7b5c04ebb4/`.
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-8c4de803-e3d9-4981-809a-f0ca9668e430/`).
- Metadata: the first Refresh added nine fingerprint rows and nine checklist flips for the batch
  (`build/verification-logs/card-data-109ce2ef-da63-4a05-a401-3e1862f4c427/`); the preparation
  Refresh confirmed no further drift
  (`build/verification-logs/card-data-5df2b470-18be-492e-a6c9-d0011081c206/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-r1`, bundle SHA-256
`d76baccbf218e4de1028ef7ed17c69bb7ffc1b429d5472cdc4c2b7f79dd795ec`: **APPROVED**, no blocking
defects. Accepted wording/test-rigor nits fixed without another review: the Havoc Demon ruling
summary now includes creatures that become creatures later; the registry test asserts no
intervening-if clause, no activated ability on the two non-Plague-Dogs members, and the fingerprint
face-name field. The Plague Dogs trigger is exercised on an injected fixture copy of the same
reviewed definition while the cast 3/3 exercises the independent activated ability; cleanup and
exile remain covered by the shared Infest expiry and family-02 exile scenarios.

## Batch

Queue-v137 consolidated full gate `verify-ffe6986e-b98e-4961-9dfc-81c0f6270328`, exit 0:
**13,319 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v137 families
(9 cards). Product commit `7eda18f7a`; remote `7eda18f7a52a5a9a3b14a077a524f4c73c30f4a1`.

## MTG applicability

All three cards are Commander-legal. CR 702.9a-b (flying), 603.6c/700.4 (dies), 611.2c (affected
set), 613.4c (layer 7c), 514.2 (until end of turn), 701.21a (sacrifice) and 121.1 (draw), plus the
two pinned later-creature rulings. Manual/GUI acceptance is **N/A**; the family reuses the shipped
mass-shrink and sacrifice-activation surfaces.
