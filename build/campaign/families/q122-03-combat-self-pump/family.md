# q122-03-combat-self-pump

Three cards whose shared typed entry is a self-pump triggered by their printed combat role. The
trigger vocabulary stays exact: `WheneverSelfAttacks`, `WheneverSelfBlocksCreature`, or the
per-blocker `WheneverSelfBecomesBlockedByCreature`.

## Cards

| Card | Oracle ID | Cost | Type | Trigger(s) | Pump |
|---|---|---|---|---|---|
| Sustainer of the Realm | `2c99d52d-f909-4494-aeee-937ae779fd4a` | `{2}{W}{W}` | Creature — Angel 2/3 | blocks | +0/+2; flying |
| Pygmy Troll | `6f18f41e-df8d-4b59-87cc-ea167823fbda` | `{1}{G}` | Creature — Troll 1/1 | becomes blocked by a creature | +1/+1 per blocker; `{G}` regenerate |
| Fortress Cyclops | `7790bd6c-75e2-4abd-87ab-e1c15f1d53ab` | `{3}{R}{W}` | Creature — Cyclops Soldier 3/3 | attacks and blocks | +3/+0 attack, +0/+3 block |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v122/families/03-combat-self-pump/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Stable typed shape and analogues

One or two `triggered_abilities` entries whose trigger is a self combat-role condition and whose
whole effect is `PumpTarget(subject: Source)`; Pygmy Troll adds the shipped `{G}` regenerate
activation.

- Sustainer of the Realm: Royal Trooper / Folk of An-Havva for `WheneverSelfBlocksCreature` with
  self pump, and the printed Flying keyword.
- Pygmy Troll: Gloom Sower for `WheneverSelfBecomesBlockedByCreature` with a trigger-object rider
  (here the pump is on the source), and Drudge Skeletons / Cudgel Troll for `Regenerate(Source)`.
- Fortress Cyclops: Brazen Wolves / Borderland Marauder for the attack self-pump and Royal Trooper
  for the block self-pump.

The per-blocker "becomes blocked by a creature" shape is correct for Pygmy Troll, whose Oracle
triggers once for each creature that blocks it. It is deliberately not merged with the
once-per-combat "becomes blocked" cards that remain blocked under issue #518.

## Rulings

Sustainer of the Realm (one pinned 2004-10-04 ruling):

| Ruling | Disposition |
|---|---|
| "It gets the bonus only once, not once per creature it blocks." | **N/A (engine scope)** — a blocker may block only one attacker (CR 509.1a) and the engine does not model effects that add blockers, so the ruling's one-blocker-blocks-multiple-attackers case is unreachable. The canary proves the reachable single-relationship trigger fires once at exactly +0/+2. |

Pygmy Troll and Fortress Cyclops have no pinned rulings.

## Canaries and tests

- Simplest canary: **Sustainer of the Realm** — blocks once for exactly +0/+2 with printed flying,
  does not pump without a block, and the pump expires during cleanup.
- Hardest canary: **Fortress Cyclops** — +3/+0 on attack and +0/+3 on block, each from its own
  trigger.
- Pygmy Troll: two blockers make two separate +1/+1 occurrences, and the printed `{G}` regeneration
  replaces lethal damage, clears the marked damage and consumes the shield.
- Off-combat: Sustainer does not pump without a declared block; Fortress Cyclops remains 3/3
  without an attack declaration.

Tests: `tricerules-core/tests/scenario/q122_batch_a.rs` (family 03) and
`tricerules-cards/tests/q122_batch_a.rs` (identity, fingerprints, typed shape).

## Evidence

- Review maps: all three maps validated by `check-card-evidence.ps1 -Preparation`
  (`build/verification-logs/card-evidence-923aadbd-379b-4721-a2c1-1b4cd2aea22e/`).
- Metadata: one refresh added exactly 12 fingerprint rows and 12 checklist flips across the batch;
  `update-card-data.ps1 -Mode Check` passed. The batch's shared refresh log is
  `build/verification-logs/card-data-1b47578c-7713-45b8-a024-b51297768719/`; the full Check log is
  `build/verification-logs/card-data-67e7e5d9-761d-4bc7-a1c3-3b9a85cd679e/`.
- Red/green logs and the batch gate are recorded after the family freeze under
  `build/campaign/queue-v122/evidence/`.

## MTG applicability

Commander-legal. CR 508.3a/508.1m (attack triggers), 509.3a and 509.3d (block and per-blocker
becomes-blocked triggers; 509.3c N/A), 602.1a/602.2 (activation), 611.2a/613.4c (until-end-of-turn
pump), 701.19 (regeneration), 702.9 (flying) and 514.2 (cleanup) are exercised. No engine, schema, relay or client surface changed.

## Review and gate

- Round 1 on bundle `836ec90fccf552033d2cf58de5b4e48a0e754e59a58053afdb5a85202f8cc031`:
  **approved for reviewed card semantics** with no blocking defects. The reviewer's remaining
  findings were record/citation corrections: mark the Sustainer ruling N/A for the engine's
  one-attacker-per-blocker scope rather than EXERCISED, correct 702.12 to 701.19, use 508.3a/508.1m
  for attack triggers, narrow the 509.3a-d and 611.2a-c ranges, and cite the full metadata Check
  log. Those corrections were applied; no card data, map or test changed semantics, so no delta
  review was requested.
- Batch gate: **PASS exit 0** — `verify-0f665743-e4c5-47e8-9915-2a128072dfbb`, 13,031 tests
  passed / 0 failed / 1 ignored across 21 suites, including CardData, the dependency boundary,
  all package format checks, all-target Clippy and the full Rust suite. One consolidated queue-v122
  gate covers q122-01-additional-cost-sacrifice..q122-03-combat-self-pump.
- Product commit `aebb51c0a43b25a72dd6264d900411f538331907`; `origin/card-campaign` matched that
  SHA at push time.
- Manual/GUI acceptance: **N/A** for changed surfaces. No client, relay, networking or privacy
  code changed.
