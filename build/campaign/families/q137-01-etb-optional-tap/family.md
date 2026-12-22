# q137-01-etb-optional-tap

Three creature cards whose shared typed shape is one `WhenSelfEntersBattlefield` trigger with a
reviewed optional one-creature `TargetingDef` and `Tap(subject: Chosen(Creature))`. The trigger is
put on the stack with its target; the controller may decline the effect as it resolves (CR 603.5).

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Leonin Snarecaster | `75f269df-ee49-44db-b256-4d005e3022fb` | `{1}{W}` | Creature — Cat Soldier 2/1 | Enters: you may tap target creature |
| Niblis of the Mist | `e059122d-b8d6-4878-bebb-e20ce6311d68` | `{2}{W}` | Creature — Spirit 2/1 | Flying; enters: you may tap target creature |
| Somnomancer | `c819ebc8-feb5-48fa-81d2-a4f5aaa4fdbb` | `{1}{W/U}` | Creature — Kithkin Wizard 2/1 | Enters: you may tap target creature |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v137/families/q137-01-etb-optional-tap/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts:
**0 / 0 / 0**.

## Rulings

No card in this family has a pinned card-specific ruling. The printed optional wording and the
one-target contract are the cards; the relevant rules are CR 603.5, 115.1 and 701.26.

## The stable typed shape

All three use Alaborn Cavalier's reviewed optional tap trigger with the event changed to
`WhenSelfEntersBattlefield`:

1. `trigger: WhenSelfEntersBattlefield`
2. `effect: [Tap(subject: Chosen((kind: Creature)))]`
3. `targeting: Some(groups: [(min: 1, max: 1, effect_indices: [0])])`
4. `may: true`

The target is chosen when the ability is put on the stack; declining at resolution leaves it
untapped. The target may be any creature, including the source or a creature controlled by another
player.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Leonin Snarecaster | Alaborn Cavalier optional tap trigger | enters instead of attacks; 2/1 Cat Soldier for `{1}{W}` |
| Niblis of the Mist | the same trigger + `Keyword::Flying` | enters instead of attacks; 2/1 Spirit for `{2}{W}` |
| Somnomancer | the same trigger | enters instead of attacks; 2/1 Kithkin Wizard for `{1}{W/U}`; hybrid paid with blue in the hardest canary |

## Canaries and tests

- Simplest canary: **Leonin Snarecaster** — cast for the exact printed cost, choose an opponent's
  creature, accept, and assert only that creature is tapped.
- Hardest canary: **Somnomancer** — the same program with the hybrid `{1}{W/U}` paid with blue.
- Niblis of the Mist proves the printed Flying keyword and a target controlled by the caster.
- An already tapped creature is a legal target and stays tapped.
- Tests: `tricerules-core/tests/scenario/q137_batch_a.rs` (six family scenarios) and
  `tricerules-cards/tests/q137_batch_a.rs` (identity, fingerprint and exact program).

## Evidence

- Red with the family RONs absent: the three canary/replication runs fail at
  `MissingCard(...)` (`build/campaign/queue-v137/evidence/q137-canary-01-*.log`,
  `q137-family-01-niblis-red.log`).
- Green: five family scenarios pass (`q137-scenario-green.log`); registry identity and exact
  shape pass, with the fingerprint row supplied by Refresh (`q137-registry-green.log`).
- Preparation: `build/verification-logs/prepare-card-batch-9b93c5b3-b407-423a-b89c-4c7b5c04ebb4/`
  (format, canonical IDs, conformance, 12 focused scenarios + 5 registry tests, authoring lint,
  review-map batch, metadata Refresh).
- Review maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-8c4de803-e3d9-4981-809a-f0ca9668e430/`).
- Metadata: the first Refresh added nine fingerprint rows and nine checklist flips for the batch
  (`build/verification-logs/card-data-109ce2ef-da63-4a05-a401-3e1862f4c427/`); the preparation
  Refresh confirmed no further drift
  (`build/verification-logs/card-data-5df2b470-18be-492e-a6c9-d0011081c206/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-r1`, bundle SHA-256
`d76baccbf218e4de1028ef7ed17c69bb7ffc1b429d5472cdc4c2b7f79dd795ec`: **APPROVED**, no blocking
defects. Accepted evidence-only findings fixed without another review: the brief's already-tapped
target case now has an actual-card scenario; Niblis and Somnomancer assert the exact mana pool is
spent; the duplicate Niblis map fixture and the fingerprint face-name assertion were corrected.
Stale-target recheck remains on the shipped generic target-receipt path; no card-specific
interaction differs from the reviewed Alaborn Cavalier analogue.

## Batch

Queue-v137 consolidated full gate `verify-ffe6986e-b98e-4961-9dfc-81c0f6270328`, exit 0:
**13,319 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v137 families
(9 cards). Product commit `7eda18f7a`; remote `7eda18f7a52a5a9a3b14a077a524f4c73c30f4a1`.

## MTG applicability

All three cards are Commander-legal. CR 603.6a (enters trigger), 603.5 (optional triggered
ability), 115.1/608.2b (one target rechecked on resolution), 701.26 (tap) and 107.4e (hybrid
payment). Manual/GUI acceptance is **N/A**; the family reuses the shipped optional-trigger prompt.
