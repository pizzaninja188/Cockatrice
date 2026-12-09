# queue-v114 family 02 — payload then draw

Five spells whose shared typed composition is a shipped targeting or untargeted payload at effect
index 0 followed by `Draw(count: 1)` at index 1. Slip Through Space also carries the face-level
Devoid CDA.

## Delivery summary

| Item | Value |
|---|---|
| Family | q114-02-payload-then-draw |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v114/` |
| Batch | queue-v114, one consolidated gate covering families 01–03 (13 cards) |
| Gate | `verify-b6f8379d-4745-409c-980c-85aeb2464f42` exit 0; 12,829 tests passed, 0 failed (queue-v114 batch covering families 01–03) |
| Status | **verified** — round 2 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Payload |
|---|---|---|---|---|
| Bandage | `c664df64-0103-462b-a0f8-c483b152974a` | `{W}` | Instant | prevent the next 1 damage to any target |
| Withstand | `ebf2816b-e042-43e9-8734-d3a896334c69` | `{2}{W}` | Instant | prevent the next 3 damage to any target |
| Refresh | `1a4c6643-c48b-4e83-b0c4-96873c13408c` | `{2}{G}` | Instant | regenerate target creature |
| Tranquil Path | `a9595011-8ddb-403a-ba35-5a79d346557e` | `{4}{G}` | Sorcery | destroy all enchantments |
| Slip Through Space | `2516949d-75bb-4aea-a41d-0298bb129471` | `{U}` | Sorcery | target creature can't be blocked this turn |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v114/families/02-payload-then-draw/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 1 / 0 / 0 /
0**.

| Ruling | Disposition |
|---|---|
| Bandage 2007-07-15: you draw when Bandage resolves, not when damage is prevented | **EXERCISED** by `q114_payload_canary_bandage_draws_then_shields_one` (draw asserted before the shield is consumed) |
| Withstand 2006-02-01: you draw when Withstand resolves, not when damage is prevented | **EXERCISED** by `q114_payload_withstand_absorbs_three_and_draws` |
| Refresh, Tranquil Path, Slip Through Space | no pinned rulings |

## The stable typed shape

`spell_effect: [<payload>, Draw(count: 1)]`, exactly the queue-v105 `payload + Draw` composition.
The targeting group names only effect 0 for Bandage, Withstand, Refresh and Slip Through Space;
Tranquil Path is untargeted. Shipped analogues: Hold at Bay / Mending Hands (prevention),
Death Ward / Mending Touch (regeneration), Back to Nature / Cleanfall (enchantment sweep),
Touch of Invisibility / Artful Dodge (can't-be-blocked restriction) and Opt (draw one).
Slip Through Space additionally reuses Complete Disregard's face-level Devoid CDA.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Bandage | Hold at Bay (prevention) + Opt (draw) | Cost `{W}`; one point of prevention; no stale-target scenario because the canary target is a player | `q114_payload_canary_bandage_draws_then_shields_one` |
| Withstand | Hold at Bay (prevention) + Opt (draw) | Cost `{2}{W}`; three points, proven with a four-damage source | `q114_payload_withstand_absorbs_three_and_draws` |
| Refresh | Death Ward (regeneration) + Opt (draw) | Cost `{2}{G}`; adds the draw | `q114_payload_refresh_regenerates_and_draws`, `q114_payload_stale_target_skips_the_draw` |
| Tranquil Path | Back to Nature (sweep) + Opt (draw) | Cost `{4}{G}`; sorcery | `q114_payload_tranquil_path_sweeps_enchantments_then_draws` |
| Slip Through Space | Touch of Invisibility (restriction + draw) + Complete Disregard (Devoid) | Cost `{U}`; colorless in every zone | `q114_payload_slip_through_space_is_colorless_and_unblockable` |

Reused evidence: the queue-v105 family owns the payload-then-draw composition, including the
stale-target draw suppression; Complete Disregard owns the Devoid CDA. This family adds the printed
amounts, targets and the colorless characteristic.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. The prevention-plus-
draw composition is new to the corpus but is the same list-of-effects form proven by the queue-v105
payloads.

## Canaries and ordering

- Simplest: **Bandage** — one point of prevention plus the draw.
- Hardest: **Slip Through Space** — Devoid on every zone, a targeted turn-scoped combat restriction
  and the draw.

## Intended red, then green

- **Canary red:** `build/campaign/queue-v114/evidence/probe-payload-bandage-shield.log` — the
  prevention amount was temporarily changed to two; the canary failed on the exact post-Bolt life
  total, then the RON was restored with md5 `OK`.
- **Focused green:** `cargo test -p tricerules-core --test scenario q114_batch_a::` — 20 passed,
  0 failed.
- **Formal red on the final bytes with all thirteen queue-v114 RONs absent:**
  `build/campaign/queue-v114/evidence/red-scenario-all-ron-absent.log` — **20 of 20** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed,
  exit **101**.
- **Green on the same bytes:** `green-scenario.log` (20 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The RONs were restored byte-identically (the canary
  probes compare md5).

## Probes run

| Probe | Observed red |
|---|---|
| Bandage prevention `1 → 2` | canary failed: 19 life instead of the printed one-point shield's 18 (`probe-payload-bandage-shield.log`) |

## Tests

- `tricerules-core/tests/scenario/q114_batch_a.rs` — six family-02 scenarios.
- `tricerules-cards/tests/q114_batch_a.rs` — family-02 registry shape test, batch identity and
  fingerprint tests.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Bandage | 2 | `/faces/0/spell_effect/0`, `/faces/0/targeting`, `/faces/0/spell_effect/1` |
| Withstand | 2 | `/faces/0/spell_effect/0`, `/faces/0/targeting`, `/faces/0/spell_effect/1` |
| Refresh | 2 | `/faces/0/spell_effect/0`, `/faces/0/targeting`, `/faces/0/spell_effect/1` |
| Tranquil Path | 2 | `/faces/0/spell_effect/0`, `/faces/0/spell_effect/1` |
| Slip Through Space | 3 | `/faces/0/characteristic_defining_abilities/0`, `/faces/0/spell_effect/0`, `/faces/0/targeting`, `/faces/0/spell_effect/1` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map and the
fingerprint table.

## Fingerprints

Added by the same single refresh
(`build/verification-logs/card-data-0391f661-83cc-4750-be91-231c58decc9d/`): 13 new rows and 13
checklist flips, no unrelated drift.

## Independent review

Round 1 on frozen bundle `24d6c7f64833ebfffdbe3341f74c2854feb4c49eed292de7aa0a24195e759699`
raised three blocking evidence defects: the registry test did not pin the exact payload filters and
targeting groups, scenario coverage did not distinguish the exact scope of several payloads, and the
family record claimed CR 611.2a/514.2 expiry without an expiry scenario. All were fixed by pinning
the full composition and absent abilities, adding the noncreature Refresh rejection, the non-Aura
Tranquil Path victim, the second-attacker Slip Through Space scope and the four-damage Withstand
proof, and marking expiry N/A. Round 2 on frozen bundle
`9280b3a939d57c7651820b26c87140c5367a74ddea05ff764fcdfea39f510d65` approved the family for reviewed
semantics with no blocking defects.

Accepted non-blocking nits, fixed where cheap: the Bandage record now says the *canary* target is a
player; the four non-Devoid spells assert an empty CDA list; the map no longer attributes the
Refresh-only stale-target scenario to the other cards. The Opt analogue wording, the full
`ObjectFilter` default-equality tightening, probe-log line numbers and the missing bundle copies of
the Check logs are accepted as evidence-only notes; the final gate re-runs the actual checks.

## MTG applicability

Commander-legal. CR 115.1, 121.1, 509.1b, 608.2b, 614.1a/615.1, 701.8, 701.19a-b and 702.114a
are cited in the RON comments and the scenario-test header and are exercised by the named
scenarios. CR 608.2c is structurally pinned by the effect order and the registry composition test.
CR 611.2a/514.2 is represented by the turn-scoped restriction and shield, but expiry is **N/A**:
no family-02 scenario advances past cleanup. No client, networking, privacy or physical-identity surface changed, so
manual/GUI acceptance is **N/A**; actual-card engine scenarios are the applicable evidence.
