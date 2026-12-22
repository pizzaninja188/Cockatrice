# queue-v115 family 03 — keyword-only remnant

Five creatures with no rules text beyond printed keywords and, on two cards, a cycling line.

## Delivery summary

| Item | Value |
|---|---|
| Family | q115-03-keyword-only-remnant |
| Cards | 5 |
| Band | simple single-primitive cohort (3–10) |
| Queue | `build/campaign/queue-v115/` |
| Batch | queue-v115, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-4fc2dea9-c821-4c3d-ad14-e53eadbad3de` exit 0; 12,848 tests passed, 0 failed |
| Status | **verified** — round 2 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Printed entries |
|---|---|---|---|---|---|
| Macetail Hystrodon | `2f1e2742-d7df-4893-abc8-cb927c500569` | `{6}{R}` | Creature — Beast | 4/4 | first strike, haste, cycling `{3}` |
| Winged Shepherd | `e18c93bc-2073-4bb6-83b4-c5c70f2d8a82` | `{5}{W}` | Creature — Angel | 3/3 | flying, vigilance, cycling `{W}` |
| Vestige of Emrakul | `55187899-c445-48e9-80b9-235eaf42f803` | `{3}{R}` | Creature — Eldrazi Drone | 3/4 | devoid, trample |
| Wind Spirit | `d4c22b68-c4cb-447a-97df-431e2f1e31f2` | `{4}{U}` | Creature — Elemental Spirit | 3/2 | flying, menace |
| Waterfall Aerialist | `736026b2-84d4-4452-ae0d-5d1b0af0a400` | `{3}{U}` | Creature — Djinn Wizard | 3/1 | flying, ward `{2}` |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v115/families/03-keyword-only-remnant/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 5 / 0 / 1**.

| Ruling | Disposition |
|---|---|
| Vestige 2015-08-25: devoid is just colorless, not colorless plus its printed colors | **EXERCISED** by `q115_keyword_vestige_is_colorless_but_keeps_red_color_identity` (empty `colors()`, red mana-cost color identity) |
| Vestige 2015-08-25: devoid works in all zones, not just the battlefield | **EXERCISED** by the same face-level assertion |
| Vestige 2015-08-25: if a card loses devoid it stays colorless | **N/A** — no family effect removes abilities |
| Vestige 2015-08-25: other effects can give a devoid card a color | **N/A** — no family effect changes color |
| Vestige 2015-08-25: devoid frame presentation | **N/A** presentation note, no rules content |
| Waterfall 2021-04-16: a spell targeting multiple warded permanents triggers each ward separately | **N/A** — this single-target Ward triggers on one permanent; the multi-permanent branch is covered by the shared engine's existing cohort |

## The stable typed shape

Printed keywords only: `keywords: [...]` plus the two cycling hand-zone activated abilities, the
face-level `CharacteristicDefiningAbility::Devoid`, and Waterfall Aerialist's shipped
`WheneverSelfBecomesTarget` Ward program. Shipped analogues: Angel of Light (flying/vigilance),
Monstrous Carabid (hand-zone cycling), Complete Disregard (Devoid CDA) and Rimeshield Frost Giant
(Ward `{N}`).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Macetail Hystrodon | Monstrous Carabid cycling + vanilla keyword entries | Cost `{6}{R}`; printed 4/4; cycling `{3}`; no must-attack rider | `q115_keyword_cycle_macetail_and_winged_pay_exact_cost_and_draw`, `q115_keyword_each_member_casts_with_exact_cost_and_printed_keywords` |
| Winged Shepherd | Angel of Light + Monstrous Carabid cycling | Cost `{5}{W}`; printed 3/3; cycling `{W}` | same two tests |
| Vestige of Emrakul | Complete Disregard CDA + Trample | Cost `{3}{R}`; printed 3/4; no spell effect | `q115_keyword_vestige_is_colorless_but_keeps_red_color_identity`, `q115_keyword_each_member_casts_with_exact_cost_and_printed_keywords` |
| Wind Spirit | Angel of Light + Menace | Cost `{4}{U}`; printed 3/2 | `q115_keyword_canary_wind_spirit_has_printed_body_and_keywords`, `q115_keyword_each_member_casts_with_exact_cost_and_printed_keywords` |
| Waterfall Aerialist | Rimeshield Frost Giant Ward `{2}` + Flying | Cost `{3}{U}`; printed 3/1; the tests enter the actual 3/1 through the engine, not a generic injection fixture | `q115_keyword_ward_declining_counters_the_spell`, `q115_keyword_ward_paying_two_lets_the_spell_resolve` |

Reused evidence: the analogues own each keyword, cycling action, Devoid CDA and Ward trigger. This
family adds the actual identities, costs, bodies and printed parameters. No new primitive or
composition.

Gaps: no engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Wind Spirit** — two static keyword entries and no other rules text.
- Hardest: **Waterfall Aerialist** — Flying plus the Ward `{2}` trigger, with both decline and exact
  payment paths.

## Intended red, then green

- **Focused green:** `q115_keyword_*` — 6 passed, 0 failed (`evidence/focused-green-keyword.log`).
- **Formal red on the final bytes with all twelve queue-v115 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **14 of 14** scenarios failed; the quiet-runner
  wrapper exited 1 and the wrapped Cargo test exited 101. `evidence/red-registry-all-ron-absent.log`
  — **5 of 5** registry tests failed with the same wrapper/child exit codes.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (14 passed, Cargo exit 0)
  and `evidence/full-green-registry.log` (5 passed, Cargo exit 0).

## Probes run

| Probe | Observed red |
|---|---|
| Wind Spirit `keywords: [Flying, Menace]` → `[Flying]` | canary failed on the missing menace keyword (`evidence/probe-keyword-wind-menace.log`) |
| Waterfall Aerialist Ward `{2}` → `{3}` | exact-two-mana payment failed with an incomplete-payment rejection (`evidence/probe-keyword-waterfall-ward.log`) |

## Tests

- `tricerules-core/tests/scenario/q115_batch_a.rs` — six family-03 scenarios.
- `tricerules-cards/tests/q115_batch_a.rs` — the keyword/cycling/Devoid/Ward shape registry test,
  batch identity test and fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Macetail Hystrodon | 2 | `/faces/0/keywords`; `/faces/0/activated_abilities/0` |
| Winged Shepherd | 2 | `/faces/0/keywords`; `/faces/0/activated_abilities/0` |
| Vestige of Emrakul | 2 | `/faces/0/characteristic_defining_abilities/0`; `/faces/0/keywords` |
| Wind Spirit | 2 | `/faces/0/keywords` |
| Waterfall Aerialist | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit passed.

## Fingerprints

The twelve queue-v115 cards were added by one refresh
(`build/verification-logs/card-data-219aad89-8a98-47c4-b2b1-9861630ca27b/`): **12 new fingerprint
rows and 12 checklist flips**, no unrelated drift. Each family record cites the same refresh.

## Independent review

Round 1 on bundle `b7224ae458a91b47328c8044033ca6c8ba39b271cc70fc73846d5d4e6f5284c1`
approved the family for reviewed semantics with no blocking defects. Accepted evidence nits were
fixed where cheap: the Devoid test now asserts `CardDefinition::color_identity()` directly; both Ward
tests now enter the actual printed 3/1 body through the engine; full green logs, per-family focused
logs and the wrapper/child exit-code wording were added. Round 2 on bundle
`a44fb202255cf5738b882470da9328c70da85e2a563167a228b07d0961479224` approved the evidence delta and
confirmed all five family RONs remained byte-identical to round 1. Card semantics did not change.

## MTG applicability

Commander-legal. CR 702.3a-b, 702.7a-b, 702.9a-b, 702.10a-b, 702.111a-b, 702.114a, 702.19a-b,
702.20a-b, 702.21a-c and 702.29a-b are cited in the RON comments or scenario header. Cycling,
Devoid, the printed keyword sets and both Ward payment paths are exercised by the named tests. The
two color-changing devoid rulings, the lose-devoid ruling and the multi-permanent Ward branch are
explicitly N/A. No client, networking, privacy or physical-identity surface changed, so manual/GUI
acceptance is **N/A**; actual-card engine scenarios are the applicable evidence.
