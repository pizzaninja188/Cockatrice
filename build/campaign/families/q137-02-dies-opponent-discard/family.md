# q137-02-dies-opponent-discard

Three creature cards whose shared typed shape is one `WhenSelfDies` trigger with
`Discard(who: EachOpponent, quantity: Exact(1))`. The only other printed clause in the family is
Flying on Screeching Buzzard.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Elvish Doomsayer | `5fba553e-81b9-419b-aa20-b2a7cfcd042b` | `{1}{B}` | Creature — Elf Shaman 1/1 | Dies: each opponent discards a card |
| Noxious Toad | `2fdc484e-b3c3-4f4e-99a1-26a1134aa1cd` | `{2}{B}` | Creature — Frog 1/1 | Dies: each opponent discards a card |
| Screeching Buzzard | `89acea5a-5601-4341-83a0-bde281c4bd85` | `{3}{B}` | Creature — Bird 2/2 | Flying; dies: each opponent discards a card |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v137/families/q137-02-dies-opponent-discard/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**1 / 0 / 0**.

## Rulings

- Elvish Doomsayer (2020-11-10): as the ability resolves, the next opponent in turn order chooses a
  card without revealing it, then each other opponent does the same; the chosen cards are
  discarded simultaneously.

## The stable typed shape

Burglar Rat's reviewed each-opponent discard with the event changed to `WhenSelfDies`:

- `trigger: WhenSelfDies`
- `effect: [Discard(who: EachOpponent, quantity: Exact(1))]`
- no target group and no optional choice.

Each opponent chooses one card from their own hidden hand; the controller is not offered a card.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Elvish Doomsayer | Burglar Rat each-opponent discard | dies instead of enters; 1/1 Elf Shaman for `{1}{B}` |
| Noxious Toad | the same effect | dies instead of enters; 1/1 Frog for `{2}{B}` |
| Screeching Buzzard | the same effect + `Keyword::Flying` | dies instead of enters; 2/2 Bird for `{3}{B}` |

## Canaries and tests

- Simplest canary: **Elvish Doomsayer** — kill the source, assert the opponent is the deciding
  player, only their hidden hand is offered, exactly one card is discarded, and the controller's
  hand is untouched.
- Hardest canary: **Screeching Buzzard** — the same path with the printed Flying keyword.
- Noxious Toad replicates the same shape for `{2}{B}`.
- Exile is not dying: Swords to Plowshares leaves the source in exile with no trigger.
- Tests: `tricerules-core/tests/scenario/q137_batch_a.rs` (four family scenarios) and
  `tricerules-cards/tests/q137_batch_a.rs` (identity, fingerprint and exact shape).

## Evidence

- Red with the family RONs absent: the canary/replication runs fail at `MissingCard(...)`
  (`build/campaign/queue-v137/evidence/q137-canary-02-*.log`).
- Green: four family scenarios pass (`q137-scenario-green.log`); registry identity and exact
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
defects. Accepted evidence/wording nits fixed without another review: "exact program" became
"exact shape"; the shape test now also asserts no intervening-if clause and the fingerprint
face-name field. The red canary logs predate a rustfmt-only change to the test file, so their line
numbers are historical; the frozen file's final-byte green logs are authoritative. The two-player
discard scenario leaves multi-opponent APNAP order to the shipped Burglar Rat/Fugitive Listener
path.

## Batch

Queue-v137 consolidated full gate `verify-ffe6986e-b98e-4961-9dfc-81c0f6270328`, exit 0:
**13,319 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v137 families
(9 cards). Product commit `7eda18f7a`; remote `7eda18f7a52a5a9a3b14a077a524f4c73c30f4a1`.

## MTG applicability

All three cards are Commander-legal. CR 603.6c/700.4 (dies), 701.9 (discard), and Elvish
Doomsayer's pinned hidden-choice ruling. Manual/GUI acceptance is **N/A**; the family reuses the
shipped hidden discard prompt.
