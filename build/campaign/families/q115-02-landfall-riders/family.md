# queue-v115 family 02 — landfall riders

Three creatures whose shared typed entry is a controller-scoped land-entry trigger plus one shipped
rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q115-02-landfall-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v115/` |
| Batch | queue-v115, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-4fc2dea9-c821-4c3d-ad14-e53eadbad3de` exit 0; 12,848 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---|---|
| Brushfire Elemental | `b33a7ec6-b22b-41cf-9312-65add1529b51` | `{R}{G}` | Creature — Elemental | 1/1 | +2/+2 self pump; haste; can't be blocked by power ≤ 2 |
| Geyserfield Stalker | `d93d98ef-a5b6-4d6f-9828-fd5943471d0f` | `{4}{B}` | Creature — Elemental | 3/2 | +2/+2 self pump; menace |
| Jaddi Offshoot | `20faefbd-059c-4aae-81e3-31683bf9f7bf` | `{G}` | Creature — Plant | 0/3 | gain 1 life; defender |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v115/families/02-landfall-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **4 / 3 / 3**.

| Ruling | Disposition |
|---|---|
| 2024-11-08 landfall triggers whenever a land enters under the controller's control, for any reason | **EXERCISED** by `q115_landfall_each_member_applies_its_printed_effect` and `q115_landfall_scopes_to_controller_and_expires_pumps` |
| 2024-11-08 a permanent already on the battlefield becoming a land does not trigger | **N/A** — no family card turns an existing permanent into a land |
| 2024-11-08 simultaneous landfall abilities go on the stack in controller-chosen order | **N/A** — no family scenario controls two simultaneous landfall triggers |
| Brushfire 2020-09-25: changing a blocker's power after it legally blocked does not undo the block | **N/A** — the scenario checks legal block pairs at declaration and does not change a blocker's power afterward; the live-power boundary is exercised with a +1/+1 counter before declaration |

## The stable typed shape

`WheneverPermanentEntersBattlefield { controller: Controller, filter: Land }` with exactly one
resolution: `PumpTarget(2, 2, Source)` on Brushfire and Geyserfield, `GainLife(1, Controller)` on
Jaddi. Brushfire's separate static line is `SelfCombatRestriction(cant_be_blocked_by power AtMost 2)`.
Shipped analogues: Akoum Hellhound's landfall self pump, Eumidian Terrabotanist's landfall life gain
and Arlinn's Wolf's power-limited block restriction.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Brushfire Elemental | Akoum Hellhound + Arlinn's Wolf | Cost `{R}{G}`; 1/1; haste; two independent entries (static restriction and trigger) | `q115_landfall_each_member_applies_its_printed_effect`, `q115_landfall_scopes_to_controller_and_expires_pumps`, `q115_landfall_brushfire_rejects_power_two_blockers_but_not_power_three` |
| Geyserfield Stalker | Akoum Hellhound + Menace | Cost `{4}{B}`; 3/2; no other rider | `q115_landfall_each_member_applies_its_printed_effect`, `q115_landfall_scopes_to_controller_and_expires_pumps` |
| Jaddi Offshoot | Eumidian Terrabotanist + Defender | Cost `{G}`; 0/3; controller life total rather than a pump | `q115_landfall_canary_jaddi_offshoot_gains_one_life`, `q115_landfall_each_member_applies_its_printed_effect` |

Reused evidence: the analogues own the land-entry trigger, self pump, life gain and block
restriction. This family adds the actual card identities, bodies, keyword riders and per-card effect
values. No new primitive or composition.

Gaps: no engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Jaddi Offshoot** — one untargeted life-gain trigger.
- Hardest: **Brushfire Elemental** — simultaneous static restriction and landfall pump, with the
  live power comparison exercised at blocker declaration.

## Intended red, then green

- **Focused green:** `q115_landfall_*` — 4 passed, 0 failed (`evidence/focused-green-landfall.log`).
- **Formal red on the final bytes with all twelve queue-v115 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **14 of 14** scenarios failed; the quiet-runner
  wrapper exited 1 and the wrapped Cargo test exited 101. `evidence/red-registry-all-ron-absent.log`
  — **5 of 5** registry tests failed with the same wrapper/child exit codes.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (14 passed, Cargo exit 0)
  and `evidence/full-green-registry.log` (5 passed, Cargo exit 0).

## Probes run

| Probe | Observed red |
|---|---|
| Jaddi Offshoot `amount: 1` → `2` | canary failed on the controller's life total (`evidence/probe-landfall-jaddi-life.log`) |
| Brushfire Elemental pump `2` → `3` | scenario failed on the expected 3/3 after one land (`evidence/probe-landfall-brushfire-pump.log`) |

## Tests

- `tricerules-core/tests/scenario/q115_batch_a.rs` — four family-02 scenarios.
- `tricerules-cards/tests/q115_batch_a.rs` — the landfall-shape registry test, batch identity test
  and fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Brushfire Elemental | 3 | `/faces/0/keywords`; `/faces/0/static_abilities/0`; `/faces/0/triggered_abilities/0` |
| Geyserfield Stalker | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |
| Jaddi Offshoot | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit passed.

## Fingerprints

The twelve queue-v115 cards were added by one refresh
(`build/verification-logs/card-data-219aad89-8a98-47c4-b2b1-9861630ca27b/`): **12 new fingerprint
rows and 12 checklist flips**, no unrelated drift. Each family record cites the same refresh.

## Independent review

Round 1 on bundle `b7224ae458a91b47328c8044033ca6c8ba39b271cc70fc73846d5d4e6f5284c1`
approved the family for reviewed semantics with no blocking defects. Accepted evidence nits were
fixed where cheap: the Jaddi canary now asserts the opponent remains at 20 life; the Brushfire block
test adds a 2/2 with a +1/+1 counter to prove the live-power comparison; the Jaddi comment now cites
CR 603.2c/603.3; full green logs, per-family focused logs and the wrapper/child exit-code wording
were added. No semantic card change was made after round 1, so no delta review is required for this
family. Accepted non-blocking note: one assertion description says “printed power-3” while the
blocker is an injected 3/3 fixture; the live threshold assertion remains valid, and the wording is
deferred optional polish.

## MTG applicability

Commander-legal. CR 119.3, 603.6a, 509.1b, 611.2c, 613.1g/613.4c, 702.3a-b, 702.10a-b, 702.111a-b
and 514.2 are cited in the RON comments or scenario header. The controller-scoped trigger, self pump,
life gain, expiry and power-limited block restriction are exercised by the named tests. The two
non-controller-entry landfall rulings and the post-block power-change ruling are explicitly N/A. No
client, networking, privacy or physical-identity surface changed, so manual/GUI acceptance is
**N/A**; actual-card engine scenarios are the applicable evidence.
