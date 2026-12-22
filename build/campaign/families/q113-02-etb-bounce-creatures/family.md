# queue-v113 family 02 — ETB bounce creatures

Four creatures whose shared typed entry is a `WhenSelfEntersBattlefield` bounce of one creature to
its owner's hand, with printed may/opponent/body variants.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-etb-bounce-creatures |
| Cards | 4 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v113/` |
| Batch | queue-v113, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-8eadd2ce-24a4-400a-9ffa-845e16db9dc6` exit 0; 12,804 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | P/T | Printed shape |
|---|---|---|---|---|---|
| Angler Drake | `620d7146-b5b3-487c-a24b-f36b10f48df4` | `{4}{U}{U}` | Creature — Drake | 4/4 | Flying; may bounce any creature |
| Mist Raven | `12654457-3aae-4046-a976-8e41c3f78927` | `{2}{U}{U}` | Creature — Bird | 2/2 | Flying; mandatory bounce any creature |
| Interstellar Effigy | `76f52fad-8db2-42f0-8e12-f4341e4c8680` | `{4}{U}` | Artifact Creature — Construct | 4/3 | bounce an opponent's creature |
| Academy Journeymage | `b400700c-1d82-4721-a166-56f88ba6ad19` | `{4}{U}` | Creature — Human Wizard | 3/2 | Wizard reduction; bounce an opponent's creature |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v113/families/02-etb-bounce-creatures/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 1 / 0 / 2**.

| Ruling | Disposition |
|---|---|
| Mist Raven 2012-05-01: the ability is mandatory; if it is the only creature, it must target itself | **EXERCISED** by `q113_bounce_mist_raven_mandatory_self_target` |
| Academy Journeymage 2018-04-27: more than one Wizard still reduces the cost by only `{1}` | **EXERCISED** by the two-Wizard block in `q113_bounce_academy_journeymage_costs_one_less_with_a_wizard` |
| Academy Journeymage 2018-04-27: opponents cannot respond between announcement and payment | **N/A** — the focused fixture pays the cost atomically; the command boundary rejects interference before payment |
| Angler Drake, Interstellar Effigy | no pinned rulings |

## The stable typed shape

`WhenSelfEntersBattlefield` with one `ReturnToOwnersHand(Chosen(kind: Creature))`, one targeting
group `min: 1, max: 1`, the printed `may` flag and the printed target controller. Angler Drake and
Mist Raven add the printed `Flying`; Academy Journeymage adds exactly one
`SpellCostModifier::ConditionalGenericReduction { amount: 1 }` for a controlled Wizard. Shipped
analogues: Man-o'-War and Aether Adept (mandatory any-creature), Voidwielder and Separatist
Voidmage (optional any-creature) and Exclusion Mage (opponent-scoped).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Angler Drake | Voidwielder (optional entry bounce) + a Flying body | Cost `{4}{U}{U}`; 4/4; any controller | `q113_bounce_each_member_bounces_the_legal_creature`, `…angler_drake_may_decline` |
| Mist Raven | Aether Adept (mandatory entry bounce) + Flying | Cost `{2}{U}{U}`; 2/2 | `q113_bounce_canary_simplest_mist_raven`, `…mandatory_self_target`, `…stale_target_fizzles` |
| Interstellar Effigy | Exclusion Mage (opponent-scoped bounce) | Cost `{4}{U}`; artifact construct 4/3 | `q113_bounce_each_member…`, `…opponent_only_members_reject_your_creature` |
| Academy Journeymage | Exclusion Mage + Arcane Epiphany (Wizard reduction) | Cost `{4}{U}`; 3/2; one printed reduction | `q113_bounce_academy_journeymage_costs_one_less_with_a_wizard`, `…opponent_only…` |

Reused evidence: the queue-v30 ETB-bounce family owns the mandatory/may/decline and stale-target
paths; Exclusion Mage owns the opponent-scoped filter; Arcane Epiphany owns the Wizard-conditional
reduction. This family adds each actual card's body, scope and exact cost.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Mist Raven** — mandatory any-creature bounce with a vanilla flying body.
- Hardest: **Academy Journeymage** — opponent-scoped bounce plus the conditional reduction, proven
  with zero, one and two Wizards.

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
| Mist Raven `power: 2 → 3` | canary failed: 3/2 where the printed 2/2 expects 2/2 (`probe-bounce.log`) |

## Tests

- `tricerules-core/tests/scenario/q113_batch_a.rs` — 7 family-02 scenarios; registered in
  `tricerules-core/tests/scenario.rs`.
- `tricerules-cards/tests/q113_batch_a.rs` — family-02 registry shape test, batch identity and
  fingerprint tests; registered in `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Angler Drake | 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |
| Mist Raven | 2 | `/faces/0/keywords/0`, `/faces/0/triggered_abilities/0` |
| Interstellar Effigy | 1 | `/faces/0/triggered_abilities/0` |
| Academy Journeymage | 2 | `/faces/0/cost_modifiers/0`, `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map.

## Fingerprints

Same single queue-v113 refresh as family 01: 12 new rows and 12 checklist flips, no unrelated
drift (`build/verification-logs/card-data-4406f65a-7472-45e0-b903-8a89cc86d914/`).

## Independent review

Round 1 on frozen bundle `2f80f4c398000517fa0d9389e2a1d226daf04d9b7f829bc1ca5b20d93d02f626`
approved the family for reviewed semantics with no blocking defects and no missing required
evidence. Accepted non-blocking nits, fixed without a semantic change:

- Mist Raven's RON comment now states the actual 2012-05-01 mandatory self-target ruling and leaves
  stale-target behavior to CR 608.2b.
- Academy Journeymage's comment now separates the two pinned rulings instead of overstating them.
- The Separatist Voidmage scope wording in this record was corrected.
- CR 704.5m was removed from the family-02 applicability sentence because no family-02 RON or
  scenario cites it.

No delta review was requested for these attribution and wording corrections. The final post-nit bundle is `16a439aedd0747cdbe1b46c5bfb0ac011e04938b342da664ac5d1ac006fc8a26`.

## MTG applicability

Commander-legal. CR 115.1/115.3, 601.2f, 603.6a, 608.2b and 702.9a-b are cited in the RON comments
and the scenario-test header and are exercised by the named scenarios. Manual/GUI acceptance is **N/A**; no client,
networking, privacy or physical-identity surface changed.
