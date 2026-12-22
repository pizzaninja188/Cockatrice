# queue-v113 family 03 — negative Aura riders

Three Auras whose shared typed entry is a negative `AttachedModifier`, each with one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-negative-aura-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v113/` |
| Batch | queue-v113, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-8eadd2ce-24a4-400a-9ffa-845e16db9dc6` exit 0; 12,804 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Printed penalty | Rider |
|---|---|---|---|---|---|
| Ancestral Vengeance | `321c4586-d27e-45ae-ba1f-3efea334a697` | `{B}{B}` | Enchantment — Aura | -1/-1 | entry: +1/+1 counter on a creature you control |
| Mists of Littjara | `c0162a6c-12d9-4b84-811a-ee6e39401863` | `{1}{U}` | Enchantment — Aura | -3/-0 | Flash; enchant creature or Vehicle |
| World-Weary | `de6e0f80-3a9e-4499-aec1-2513a0264538` | `{3}{B}{B}` | Enchantment — Aura | -4/-4 | basic landcycling `{1}{B}` |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v113/families/03-negative-aura-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **2 / 0 / 2**.

| Ruling | Disposition |
|---|---|
| Ancestral Vengeance 2014-11-24: if the penalty makes toughness 0, the creature and Aura are put into the graveyard; the entry ability still applies | **EXERCISED** by `q113_negative_aura_ancestral_vengeance_kills_a_one_toughness_creature` |
| Ancestral Vengeance 2014-11-24: an illegal enchant target means the Aura does not resolve or trigger | **COVERED BY THE SHARED AURA PATH** — `q113_aura_pump_fizzled_divine_favor_gains_no_life` exercises the same `AuraAttach` fizzle; no Ancestral-specific branch exists |
| World-Weary 2021-06-18: basic landcycling searches a basic land rather than drawing | **EXERCISED** by `q113_negative_aura_world_weary_landcycles` |
| World-Weary 2021-06-18: typecycling is cycling for triggers and restrictions | **N/A** — no cycling-trigger or cycling-restriction card is in this scenario |
| Mists of Littjara | no pinned rulings |

## The stable typed shape

`AuraAttach()` plus a negative `StaticAbilityDef::AttachedModifier`. Ancestral Vengeance adds one
`WhenSelfEntersBattlefield` `PutCounters(PlusOnePlusOne, 1)` targeting a creature you control;
Mists of Littjara adds `Keyword::Flash` and the `creature-or-Vehicle` attach branch; World-Weary adds
one hand-zone `{1}{B}` + `DiscardSelf` `SearchLibrary(BasicLand)` activation. Shipped analogues:
Dead Weight (negative Aura), New Horizons (entry counter Aura), Song of Stupefaction and Flood the
Engine (creature-or-Vehicle attach), Absorb Vis (exact `{1}{B}` basic landcycling).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Ancestral Vengeance | Dead Weight (negative Aura) + New Horizons (entry counter) | `{B}{B}`; -1/-1; counter targets a creature you control | `q113_negative_aura_ancestral_vengeance_puts_the_counter`, `…kills_a_one_toughness_creature` |
| Mists of Littjara | Song of Stupefaction (creature-or-Vehicle) + Gift of Granite (Flash) + Dead Weight | `{1}{U}`; -3/-0 | `q113_negative_aura_canary_simplest_mists_of_littjara`, `…mists_enchants_a_vehicle`, `…each_member…` |
| World-Weary | Absorb Vis (exact `{1}{B}` basic landcycling) + Dead Weight | `{3}{B}{B}`; -4/-4 | `q113_negative_aura_world_weary_landcycles`, `…stale_target_fizzles`, `…each_member…` |

Reused evidence: Dead Weight owns the negative attached modifier; New Horizons owns the entry
counter and its target filter; Song of Stupefaction owns the creature-or-Vehicle attach; Absorb Vis
owns the exact basic landcycling shape. This family adds each actual card's printed penalty and
rider.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Mists of Littjara** — Flash, one attach branch and one modifier.
- Hardest: **World-Weary** — the largest penalty plus hand-zone basic landcycling and a stale-target
  path.

## Intended red, then green

- **Red on the final frozen bytes** with all twelve queue-v113 RONs absent:
  `build/campaign/queue-v113/evidence/red-scenario-all-ron-absent.log` — **22 of 22** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed,
  exit **101**.
- **Green on the same bytes:** `green-scenario.log` (22 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**).

## Probes run

| Probe | Observed red |
|---|---|
| World-Weary `-4/-4 → -3/-3` | each-member scenario failed: 3/3 on a 6/6 where the printed -4/-4 expects 2/2 (`probe-negative-aura.log`) |

## Tests

- `tricerules-core/tests/scenario/q113_batch_a.rs` — 7 family-03 scenarios; registered in
  `tricerules-core/tests/scenario.rs`.
- `tricerules-cards/tests/q113_batch_a.rs` — family-03 registry shape test, batch identity and
  fingerprint tests; registered in `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Ancestral Vengeance | 3 | `/faces/0/spell_effect/0`, `/faces/0/triggered_abilities/0`, `/faces/0/static_abilities/0` |
| Mists of Littjara | 3 | `/faces/0/keywords/0`, `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0` |
| World-Weary | 3 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/activated_abilities/0` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map.

## Fingerprints

Same single queue-v113 refresh as family 01: 12 new rows and 12 checklist flips, no unrelated
drift (`build/verification-logs/card-data-4406f65a-7472-45e0-b903-8a89cc86d914/`).

## Independent review

Round 1 on frozen bundle `2f80f4c398000517fa0d9389e2a1d226daf04d9b7f829bc1ca5b20d93d02f626`
approved the family for reviewed semantics with no blocking defects and no missing required
evidence. Accepted non-blocking nits, fixed without a semantic change:

- Ancestral Vengeance now cites CR 122.1a for counters and no longer claims the rulings establish an
  unstated counter-plus-enchant interaction.
- World-Weary now cites CR 702.29e-f for typecycling and CR 701.23b for a failed search, and no
  longer overstates what the pinned rulings confirm.
- The "two/three independent typed entries" counts were corrected.
- The Mists of Littjara map now describes the actual canary (instant-speed cast on the opponent's
  turn) and names the separate Vehicle-attach scenario.
- Ancestral Vengeance's map no longer cites the each-member loop, which does not cover it; the
  family record now counts seven scenarios and its CR list is corrected.

No delta review was requested for these comment, map-description and record corrections. The final post-nit bundle is `16a439aedd0747cdbe1b46c5bfb0ac011e04938b342da664ac5d1ac006fc8a26`.

## MTG applicability

Commander-legal. CR 122.1a, 303.4a, 603.6a, 608.2b, 613.4c, 702.8a, 702.29e-f, 701.23a-b, 701.24
and 704.5m are cited in the RON comments and the scenario-test header and are exercised by the named
scenarios. Manual/GUI
acceptance is **N/A**; no client, networking, privacy or physical-identity surface changed.
