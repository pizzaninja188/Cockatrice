# queue-v115 family 01 — attack trigger riders

Four creatures whose shared typed entry is `WheneverSelfAttacks` plus exactly one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q115-01-attack-trigger-riders |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v115/` |
| Batch | queue-v115, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-4fc2dea9-c821-4c3d-ad14-e53eadbad3de` exit 0; 12,848 tests passed, 0 failed |
| Status | **verified** — round 2 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---|---|
| Aerial Guide | `b56c0846-e465-4251-93ea-2e3e7be8dffc` | `{2}{U}` | Creature — Drake | 2/2 | another target attacking creature gains flying |
| Niblis of the Urn | `3ea7a555-d6fa-4cc9-9348-784e6f9a8cfc` | `{1}{W}` | Creature — Spirit | 1/1 | optional tap of target creature |
| Nightveil Sprite | `8ac23863-0aa7-41bc-b9b7-c5f0566172cf` | `{1}{U}` | Creature — Faerie Rogue | 1/2 | surveil 1 |
| Vicious Conquistador | `26b077df-7a05-459a-b5ff-bf27767bb519` | `{B}` | Creature — Vampire Soldier | 1/2 | each opponent loses 1 life |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v115/families/01-attack-trigger-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 1 / 0**.

| Ruling | Disposition |
|---|---|
| Nightveil Sprite 2024-01-12: the controller performs the printed actions in sequence; this trigger's only instruction is the surveil | **EXERCISED** by `q115_attack_nightveil_sprite_surveils_exactly_one` (private top-card choice, graveyard placement) |

## The stable typed shape

`TriggerCondition::WheneverSelfAttacks { minimum_other_attackers: 0 }` on the source, with one
resolution and no other rules text except printed static keywords. Aerial Guide uses
`GrantKeywords(Chosen(Attacking, excluded_objects: [Source]), Flying)`; Niblis uses optional
`Tap(Chosen(Creature))`; Nightveil uses `LibraryPartition(Surveil, 1)`; Vicious uses
`LoseLife(Fixed(1), EachOpponent)`. Shipped analogues: Pegasus Courser (source-excluding attacker
grant), Alaborn Cavalier (optional attack tap), Appendage Amalgam (attack surveil) and Pulse Tracker
(each-opponent attack drain). The exact `Attacking` role excludes an unannounced bystander as well as
the source.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Aerial Guide | Pegasus Courser | Cost `{2}{U}`; printed 2/2 flier; exact source-excluding target group is explicitly pinned | `q115_attack_aerial_guide_grants_flying_only_to_another_attacker` |
| Niblis of the Urn | Alaborn Cavalier | Cost `{1}{W}`; printed 1/1 flier; target may be any creature | `q115_attack_niblis_optional_tap_taps_only_when_accepted` |
| Nightveil Sprite | Appendage Amalgam | Cost `{1}{U}`; printed 1/2 flier; surveil rider is the trigger's only effect | `q115_attack_nightveil_sprite_surveils_exactly_one` |
| Vicious Conquistador | Pulse Tracker | Cost `{B}`; printed 1/2 body; no other keyword | `q115_attack_canary_vicious_conquistador_drains_each_opponent_not_its_controller` |

Reused evidence: the analogues own the trigger, target and resolution primitives. This family adds
the actual card identities, bodies, riders and source/target scopes. No family card uses a new
primitive or composition.

Gaps: no engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Vicious Conquistador** — untargeted attack trigger with a seat-generic opponent drain.
- Hardest: **Aerial Guide** — source-excluding target group around an attacking-only keyword grant,
  including a rejected self-target path.

## Intended red, then green

- **Focused green:** `q115_attack_*` — 4 passed, 0 failed (`evidence/focused-green-attack.log`).
- **Formal red on the final bytes with all twelve queue-v115 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **14 of 14** scenarios failed; the quiet-runner
  wrapper exited 1 and the wrapped Cargo test exited 101. `evidence/red-registry-all-ron-absent.log`
  — **5 of 5** registry tests failed with the same wrapper/child exit codes.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (14 passed, Cargo exit 0)
  and `evidence/full-green-registry.log` (5 passed, Cargo exit 0). All RONs were restored
  byte-identically.

## Probes run

| Probe | Observed red |
|---|---|
| Vicious Conquistador `Fixed(1)` → `Fixed(2)` | canary failed on the defending opponent's life (`evidence/probe-attack-vicious-life.log`) |
| Aerial Guide `excluded_objects: [Source]` → `[]` | canary failed because the published target set no longer excluded the source (`evidence/probe-attack-aerial-source-exclusion.log`) |

## Tests

- `tricerules-core/tests/scenario/q115_batch_a.rs` — four family-01 scenarios.
- `tricerules-cards/tests/q115_batch_a.rs` — the attack-shape registry test, batch identity test and
  fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Aerial Guide | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` + `/targeting` |
| Niblis of the Urn | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` + `/targeting` |
| Nightveil Sprite | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |
| Vicious Conquistador | 1 | `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit passed.

## Fingerprints

The twelve queue-v115 cards were added by one refresh
(`build/verification-logs/card-data-219aad89-8a98-47c4-b2b1-9861630ca27b/`): **12 new fingerprint
rows and 12 checklist flips**, no unrelated drift. Each family record cites the same refresh.

## Independent review

Round 1 on bundle `b7224ae458a91b47328c8044033ca6c8ba39b271cc70fc73846d5d4e6f5284c1`
approved the family for reviewed semantics with no blocking defects. Accepted evidence nits were
fixed where cheap: the Aerial Guide target role was tightened from `AttackingOrBlocking` to the exact
printed `Attacking` and a nonattacking bystander was added; presentation indices are now asserted for
all four triggers; full green logs, per-family focused logs and the wrapper/child exit-code wording
were added. Round 2 on bundle
`a44fb202255cf5738b882470da9328c70da85e2a563167a228b07d0961479224` approved the semantic delta and
confirmed no other card semantics changed.

Accepted non-blocking notes not requiring another review: the bystander assertion cannot distinguish
the two roles at declare-attackers time, so the exact typed filter is additionally pinned by the
registry test; and the Brushfire test's injected 3/3 blocker is labelled from its injected current
body, not from the printed Savannah Lions card. The latter wording is deferred optional polish.

## MTG applicability

Commander-legal. CR 102.1, 115.1/601.2c, 119.3, 508.3a/603.2c, 603.5, 701.25a-b and 701.26 are cited
in the RON comments or scenario header. The Aerial Guide target exclusion, Niblis optional tap,
Nightveil private surveil and Vicious opponent scope are exercised by the named scenarios. No client,
networking, privacy or physical-identity surface changed, so manual/GUI acceptance is **N/A**;
actual-card engine scenarios are the applicable evidence.
