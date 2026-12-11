# q135-01-etb-mill

Three creature cards whose shared typed shape is one `WhenSelfEntersBattlefield` trigger with
`MillTargetPlayer(count: 4, target: AnyPlayer)`. The only other printed clause in the family is
Wall of Lost Thoughts' Defender keyword.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Homarid Explorer | `ac30745c-addf-433a-be73-d3d9f4cc4328` | `{3}{U}` | Creature — Homarid Scout 3/3 | Enters: target player mills four cards |
| Returned Centaur | `223c97fb-dc96-41ba-be9d-bad9b5e4876f` | `{3}{B}` | Creature — Zombie Centaur 2/4 | Enters: target player mills four cards |
| Wall of Lost Thoughts | `49b80368-d38a-4877-b1de-f3b5f3d40d4d` | `{1}{U}` | Creature — Wall 0/4 | Defender; enters: target player mills four cards |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v135/families/q135-01-etb-mill/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **0 / 0 / 0**.

## Rulings

No card in this family has a pinned card-specific ruling. The printed count and the target-player
choice are the cards; the mill and short-library behavior are CR 701.17a-b.

## The stable typed shape

- Homarid Explorer: `WhenSelfEntersBattlefield → MillTargetPlayer(count: 4, target: AnyPlayer)`.
- Returned Centaur: the same entry trigger and effect.
- Wall of Lost Thoughts: `Keyword::Defender` plus the same entry trigger and effect.

The target player is chosen on announcement and is rechecked on resolution (CR 115.1, 608.2b). The
effect mills exactly four cards, as many as possible from a shorter library.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Homarid Explorer | Watcher of the Wayside target-player mill trigger | 3/3 Homarid Scout for `{3}{U}`; exactly four cards and no life gain |
| Returned Centaur | Watcher of the Wayside target-player mill trigger | 2/4 Zombie Centaur for `{3}{B}`; exactly four cards and no life gain |
| Wall of Lost Thoughts | Watcher of the Wayside target-player mill trigger + Wall of Water Defender | 0/4 Wall for `{1}{U}`; exactly four cards and no life gain |

## Canaries and tests

- Simplest canary: **Homarid Explorer** — the entry trigger mills exactly four cards from the chosen
  opponent and leaves both libraries otherwise unchanged.
- Hardest canary: **Wall of Lost Thoughts** — the same trigger plus the Defender keyword.
- Returned Centaur proves the target may be the controller.
- Tests: `tricerules-core/tests/scenario/q135_batch_a.rs` (family 01 scenarios) and
  `tricerules-cards/tests/q135_batch_a.rs` (identity, fingerprints and typed shape).

## Evidence

- Red with the ten queue-v135 RONs absent: scenario **0 passed / 11 failed**; registry **1 passed / 4 failed** (the fingerprint-only test passes without the RONs;
  every card-dependent test fails) (`build/campaign/queue-v135/evidence/q135-red-scenario.log`,
  `q135-red-registry.log`).
- Final green: scenario **11/11** (`q135-scenario-green.log`); registry **5/5**
  (`q135-registry-green.log`).
- Canaries on the final bytes: Homarid Explorer
  (`q135-canary-mill-simplest-homarid.log`) and Wall of Lost Thoughts
  (`q135-canary-mill-hardest-wall.log`). Each log names its exact test; the command is the focused `cargo test -p tricerules-core --test scenario <test name>` run recorded in the evidence log.
- Review maps: all ten maps and their executable test references validated by
  `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-6a7e5777-92ec-4854-8e8c-74e39a7c904e/`).
- Presentation audit: full `presentation-audit --check` exit 0, **0 unresolved or invalid nodes**
  (`build/verification-logs/20261211-164629-957-Offline-card-author.log`).
- Focused formatting, canonical IDs, conformance, exact tests and authoring lint:
  `prepare-card-batch` exit 0
  (`build/verification-logs/prepare-card-batch-f41cbc4c-170d-4cc6-9377-03ea54e29f0f/`).
- Metadata: the first Refresh added exactly ten fingerprint rows and ten checklist flips for the
  batch, no unrelated drift
  (`build/verification-logs/card-data-d91606d7-125d-40fd-bfab-04789a88af4b/`); the final prepare
  Refresh confirmed no further drift
  (`build/verification-logs/card-data-132d088d-ffc2-47a7-a317-63bc0e099bbb/`).

## Review

Round 1 independent review of frozen bundle `review-bundle-r1`, bundle SHA-256
`dbfc52cf7e80855556fc7a33986cca39f9c35bf80f67cfe51ae1b047758cd52f`: **APPROVED** for reviewed
semantics, no blocking defects. Round 2 delta review of `review-bundle-final`, bundle SHA-256
`4f74f9866981c21bef30d1abe4e1fded09bce3f28af44a454757c7fa35b56709`: **APPROVED**, no blocking
defects. Accepted evidence-only nits fixed without another review: final-byte red evidence (0/11
scenario), short-library/all-counter-kind/empty-selection/source-only coverage, map `covers`
wording, and the metadata citation. Manual/GUI acceptance is **N/A**.

## Batch

Queue-v135 consolidated full gate `verify-0c7fed03-586f-4fdc-b763-7d88d92bd708`, exit 0:
**13,282 passed / 0 failed / 1 ignored across 21 suites**, covering all three queue-v135 families
(10 cards). Product commit `042b80d2f`; remote
`042b80d2f5e248c9718fa7978a30250aabd7768c`.

## MTG applicability

All three cards are Commander-legal. CR 115.1 (target player), 603.6a (enters trigger), 608.2b
(stale target), 701.17a-b (mill) and 702.3 (defender). Manual/GUI acceptance is **N/A**.
