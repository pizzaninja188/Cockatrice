# q135-03-etb-bounce

Four creature cards whose shared typed shape is one `WhenSelfEntersBattlefield` trigger using the
reviewed untargeted choose-and-return program: `ChoosePermanents(creature you control, 1..1)` then
`ReturnToOwnersHand(PreviousEffectObject)`. The independent printed lines are Flash, Flying and the
source-only unblockable static.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Keymaster Rogue | `b8c0c102-f0ef-4ab6-9b1a-ee82ee159c54` | `{3}{U}` | Creature — Human Rogue 3/2 | Can't be blocked; enters: return a creature you control to hand |
| Shrieking Drake | `2a8e14be-6f93-428d-a204-e2399dc93797` | `{U}` | Creature — Drake 1/1 | Flying; enters: return a creature you control to hand |
| Storm Sculptor | `e43eb15e-e910-4165-b9df-25cbe7054e0a` | `{3}{U}` | Creature — Merfolk Wizard 3/2 | Can't be blocked; enters: return a creature you control to hand |
| Whitemane Lion | `e8d6084b-9b72-438e-a30a-851b888f3e4d` | `{1}{W}` | Creature — Cat 2/2 | Flash; enters: return a creature you control to hand |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v135/families/q135-03-etb-bounce/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **1 / 2 / 2 / 2**.

## Rulings

- Keymaster Rogue (2013-01-24): the ability is not optional; if it is the only creature you control,
  it returns itself.
- Shrieking Drake (2024-06-07): the ability does not target; the Drake may return itself, and must
  when alone.
- Storm Sculptor (2017-09-29): the ability does not target; it is mandatory and may return itself.
- Whitemane Lion (2022-12-08): the ability does not target; the Lion may return itself, and must
  when alone.

## The stable typed shape

All four cards use the same authored program:

1. `ChoosePermanents(filter: creature you control, min: 1, max: 1)`;
2. `ReturnToOwnersHand(subject: PreviousEffectObject)`.

The chosen creature is not a target (CR 115.1d, 608.2c-d). The source is on the battlefield when
the trigger resolves, so the singleton choice is always legal even when it is the only creature.
The independent printed entries are `Keyword::Flash` (Whitemane Lion), `Keyword::Flying` (Shrieking
Drake), and `StaticAbilityDef::SelfCombatRestriction { cant_be_blocked: true }` (Keymaster Rogue,
Storm Sculptor).

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Keymaster Rogue | Azorius Chancery choose-and-return program + Phantom Warrior unblockable static | 3/2 Human Rogue for `{3}{U}`; creature filter instead of land; can return itself |
| Shrieking Drake | Azorius Chancery choose-and-return program | 1/1 Drake for `{U}`; adds Flying |
| Storm Sculptor | Azorius Chancery choose-and-return program + Phantom Warrior unblockable static | 3/2 Merfolk Wizard for `{3}{U}`; creature filter instead of land |
| Whitemane Lion | Azorius Chancery choose-and-return program | 2/2 Cat for `{1}{W}`; adds Flash |

## Canaries and tests

- Simplest canary: **Shrieking Drake** — the entry trigger returns the Drake itself when it is the
  only creature, and Flying is effective.
- Hardest canary: **Whitemane Lion** — Flash allows an instant-timed cast during the opponent's main
  phase, then the entry trigger returns the Lion itself.
- Keymaster Rogue proves the controller chooses among multiple own creatures, never an
  opponent's, and that an empty selection is rejected; Storm Sculptor proves the singleton entry
  returns itself while the registry test proves the program is a resolution choice with no target.
  The shared unblockable test proves both statics are source-only (an ordinary attacker remains
  blockable) and rejected as blockers.
- Tests: `tricerules-core/tests/scenario/q135_batch_a.rs` (family 03 scenarios) and
  `tricerules-cards/tests/q135_batch_a.rs` (identity, fingerprints and typed shape).

## Evidence

- Red with the ten queue-v135 RONs absent: scenario **0 passed / 11 failed**; registry **1 passed / 4 failed** (the fingerprint-only test passes without the RONs;
  every card-dependent test fails) (`build/campaign/queue-v135/evidence/q135-red-scenario.log`,
  `q135-red-registry.log`).
- Final green: scenario **11/11** (`q135-scenario-green.log`); registry **5/5**
  (`q135-registry-green.log`).
- Canaries on the final bytes: Shrieking Drake
  (`q135-canary-bounce-simplest-shrieking.log`) and Whitemane Lion
  (`q135-canary-bounce-hardest-whitemane.log`). Each log names its exact test; the command is the focused `cargo test -p tricerules-core --test scenario <test name>` run recorded in the evidence log.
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

All four cards are Commander-legal. CR 115.1d and 608.2c-d (resolution choice, not a target), 400.7
(new object after a zone change), 509.1b (unblockable), 603.6a (enters trigger), 702.8a (flash) and
702.9a-b (flying). Manual/GUI acceptance is **N/A**.
