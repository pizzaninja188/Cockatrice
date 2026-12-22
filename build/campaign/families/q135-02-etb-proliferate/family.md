# q135-02-etb-proliferate

Three creature cards whose shared typed shape is one `WhenSelfEntersBattlefield` trigger with the
`Proliferate` effect. Huatli's Raptor adds the printed Vigilance keyword.

## Cards

| Card | Oracle ID | Cost | Type | Shape |
|---|---|---|---|---|
| Bloom Hulk | `c99896a8-8b58-4946-8f2d-b4e2562f278a` | `{3}{G}` | Creature — Plant Elemental 4/4 | Enters: proliferate |
| Huatli's Raptor | `999ece12-0f1f-4b20-a600-b7f1a584bbb4` | `{G}{W}` | Creature — Dinosaur 2/3 | Vigilance; enters: proliferate |
| Kiora's Dambreaker | `795b903b-5260-4c06-b26f-a89cecdfa1f8` | `{5}{U}` | Creature — Leviathan 5/6 | Enters: proliferate |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v135/families/q135-02-etb-proliferate/`, copied from the pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Ruling counts: **6 / 6 / 6**.

## Rulings

All three cards share the six pinned 2023-02-04 proliferate rulings: the opponent response window
ends when choices begin; any number (including zero) of permanents and/or players may be chosen;
each chosen object gets one counter of each kind it already has; counters on nonbattlefield cards
are not eligible; +1/+1 and -1/-1 counters annihilate pairwise as a state-based action; and a
"whenever you proliferate" trigger fires even with zero choices.

## The stable typed shape

- Bloom Hulk: `WhenSelfEntersBattlefield → Proliferate`.
- Huatli's Raptor: `Keyword::Vigilance` plus the same entry trigger and effect.
- Kiora's Dambreaker: the same entry trigger and effect.

The effect takes no target. It parks a `Proliferate` resolution choice whenever a counter-bearing
permanent or player exists, and resolves immediately with no choice when none exists.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Bloom Hulk | Atraxa, Praetors' Voice Proliferate effect + Ezuri, Stalker of Spheres entry trigger | 4/4 Plant Elemental for `{3}{G}`; no other rider |
| Huatli's Raptor | Atraxa, Praetors' Voice Proliferate effect + Ezuri, Stalker of Spheres entry trigger | 2/3 Dinosaur for `{G}{W}`; adds Vigilance |
| Kiora's Dambreaker | Atraxa, Praetors' Voice Proliferate effect + Ezuri, Stalker of Spheres entry trigger | 5/6 Leviathan for `{5}{U}`; no other rider |

## Canaries and tests

- Simplest canary: **Bloom Hulk** — the entry trigger adds one more +1/+1 counter and one more Stun counter to the
  chosen counter-bearing creature.
- Hardest canary: **Huatli's Raptor** — Vigilance plus the zero-choice proliferate path.
- Kiora's Dambreaker proves a player counter (poison) can be chosen.
- Tests: `tricerules-core/tests/scenario/q135_batch_a.rs` (family 02 scenarios) and
  `tricerules-cards/tests/q135_batch_a.rs` (identity, fingerprints and typed shape).

## Evidence

- Red with the ten queue-v135 RONs absent: scenario **0 passed / 11 failed**; registry **1 passed / 4 failed** (the fingerprint-only test passes without the RONs;
  every card-dependent test fails) (`build/campaign/queue-v135/evidence/q135-red-scenario.log`,
  `q135-red-registry.log`).
- Final green: scenario **11/11** (`q135-scenario-green.log`); registry **5/5**
  (`q135-registry-green.log`).
- Canaries on the final bytes: Bloom Hulk
  (`q135-canary-proliferate-simplest-bloom.log`) and Huatli's Raptor
  (`q135-canary-proliferate-hardest-huatali.log`). Each log names its exact test; the command is the focused `cargo test -p tricerules-core --test scenario <test name>` run recorded in the evidence log.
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

All three cards are Commander-legal. CR 603.6a (enters trigger), 701.34 (proliferate), 122.1a
(counters) and 702.20 (vigilance). Manual/GUI acceptance is **N/A**.
