# queue-v113 family 01 — Aura pump riders

Five Auras whose shared typed entry is a positive `AttachedModifier` pump, each with at most one
additional shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-aura-pump-riders |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v113/` |
| Batch | queue-v113, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-8eadd2ce-24a4-400a-9ffa-845e16db9dc6` exit 0; 12,804 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Printed pump | Rider |
|---|---|---|---|---|---|
| Divine Favor | `bffa18c3-642c-4239-b425-238599007976` | `{1}{W}` | Enchantment — Aura | +1/+3 | entry: gain 3 life |
| Grafted Identity | `e4fb97b5-0d4a-4c9a-bd51-42ff723b5854` | `{2}{U}{U}` | Enchantment — Aura | +1/+1 | additional sacrifice + control |
| Senseless Rage | `5036fe35-43c6-45af-99d5-7b79ebcfc406` | `{1}{R}` | Enchantment — Aura | +2/+2 | madness `{1}{R}` |
| Vineweft | `f4a2d9eb-7f2b-4ee6-b38e-cf6e3a837b49` | `{G}` | Enchantment — Aura | +1/+1 | `{4}{G}`: return this card from the graveyard |
| Tricks of the Trade | `9fd288d6-445e-4605-b206-aab43e300dde` | `{3}{U}` | Enchantment — Aura | +2/+0 | can't be blocked |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v113/families/01-aura-pump-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 0 / 9 / 1 / 0**.

| Ruling | Disposition |
|---|---|
| Divine Favor 2014-07-18: an illegal target means the Aura does not resolve, enter or trigger | **EXERCISED** by `q113_aura_pump_fizzled_divine_favor_gains_no_life` (Murder in response; no life gain) |
| Senseless Rage 2022-12-08: discard moves the card to exile and counts as discarded | **EXERCISED** by `q113_aura_pump_senseless_rage_casts_for_madness` (discarded by Mind Rot, then cast from exile) |
| Senseless Rage 2022-12-08: cast for madness ignores timing and uses the printed madness cost | **EXERCISED** by the same scenario (exact `{1}{R}` spent, Aura resolves) |
| Senseless Rage 2022-12-08: a permanent card cast for madness is put onto the battlefield | **EXERCISED** by the same scenario (Aura attaches and pumps) |
| Senseless Rage 2022-12-08: mana value is the printed mana cost, not the madness cost | **N/A** — no scenario reads this card's mana value while on the stack |
| Senseless Rage 2022-12-08: decline is final; cost increases/copy/counter interactions | **N/A** — the family does not discard to decline, counter or copy this Aura |
| Vineweft 2014-07-18: the last ability is activatable only from the graveyard | **EXERCISED** by `q113_aura_pump_vineweft_returns_itself_from_the_graveyard` (battlefield activation rejected, graveyard activation accepted) |
| Grafted Identity, Tricks of the Trade | no pinned rulings |

## The stable typed shape

`SpellEffectKind::AuraAttach` plus a positive `StaticAbilityDef::AttachedModifier`. Each member
carries exactly the printed pump; Grafted Identity also carries `ControlsAttached` and the printed
`AdditionalCost::SacrificePermanent`, Senseless Rage carries `StaticAbilityDef::Madness { cost }`,
Vineweft carries one graveyard `ReturnToOwnersHand(Source)` activation, Divine Favor carries one
entry `GainLife(3)`, and Tricks of the Trade carries `restriction.cant_be_blocked` inside its
modifier. Shipped analogues: Chosen by Heliod, Gift of Paradise, Yavimaya's Embrace, Arrogant Wurm,
Bestial Bloodline and Aether Tunnel.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Divine Favor | Gift of Paradise (entry life Aura) + Chosen by Heliod (pump Aura) | Cost `{1}{W}`; +1/+3; no granted mana ability | `q113_aura_pump_canary_simplest_divine_favor`, `…each_member_applies_printed_pump`, `…fizzled…` |
| Grafted Identity | Yavimaya's Embrace (control + pump) + Artillerize (sacrifice cost) | Cost `{2}{U}{U}`; +1/+1; sacrifice a creature; no trample | `q113_aura_pump_hardest_grafted_identity_sacrifices_and_controls`, `…cost_is_not_refunded` |
| Senseless Rage | Arrogant Wurm (Madness) + a printed pump Aura | Cost `{1}{R}`; +2/+2; madness `{1}{R}` | `q113_aura_pump_senseless_rage_casts_for_madness`, `…each_member…` |
| Vineweft | Bestial Bloodline (exact graveyard self-return shape) | Cost `{G}`; +1/+1; `{4}{G}` return (same as Bestial Bloodline) | `q113_aura_pump_vineweft_returns_itself_from_the_graveyard` |
| Tricks of the Trade | Aether Tunnel (can't-be-blocked attached modifier) | Cost `{3}{U}`; +2/+0 | `q113_aura_pump_tricks_of_the_trade_is_unblockable` |

Reused evidence: Chosen by Heliod and Gift of Paradise own the entry-trigger and attached-modifier
composition; Yavimaya's Embrace owns control plus attached pump; Arrogant Wurm owns the Madness
static; Bestial Bloodline owns the exact graveyard activation; Aether Tunnel owns the blocking
restriction. This family adds each actual card's printed values and riders.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed. Grafted Identity is
the first shipped Aura with an additional cost and Senseless Rage the first with Madness, but both
are compositions of existing typed entries and are proven end to end by their scenarios.

## Canaries and ordering

- Simplest: **Divine Favor** — one entry trigger and one attached pump.
- Hardest: **Grafted Identity** — sacrifice paid before resolution, control-layer change and pump,
  with a second stale-target scenario proving the cost is not refunded.

## Intended red, then green

- **Red on the final frozen bytes** with all twelve queue-v113 RONs absent:
  `build/campaign/queue-v113/evidence/red-scenario-all-ron-absent.log` — **22 of 22** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed,
  exit **101**.
- **Green on the same bytes:** `green-scenario.log` (22 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The twelve RONs were restored byte-identically
  between the red and green runs (md5 compared for each probe restore).

## Probes run

Each probe was applied, observed with a targeted Cargo run for the intended failure, then restored
byte-identically with md5 compared.

| Probe | Observed red |
|---|---|
| Divine Favor `delta_toughness: 3 → 2` | canary failed: 3/4 where printed +1/+3 expects 3/5 (`probe-aura.log`) |

## Tests

- `tricerules-core/tests/scenario/q113_batch_a.rs` — 8 family-01 scenarios plus a shared engine and
  Madness fixture. Registered in `tricerules-core/tests/scenario.rs`.
- `tricerules-cards/tests/q113_batch_a.rs` — family-01 registry shape test, batch identity and
  fingerprint tests. Registered in `tricerules-cards/tests/suites/mechanic_registry.rs`.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Divine Favor | 3 | `/faces/0/spell_effect/0`, `/faces/0/triggered_abilities/0`, `/faces/0/static_abilities/0` |
| Grafted Identity | 4 | `/faces/0/additional_costs/0`, `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/static_abilities/1` |
| Senseless Rage | 3 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/static_abilities/1` |
| Vineweft | 3 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/activated_abilities/0` |
| Tricks of the Trade | 2 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map and the
fingerprint table.

## Fingerprints

The twelve queue-v113 cards were added by one refresh
(`build/verification-logs/card-data-4406f65a-7472-45e0-b903-8a89cc86d914/`): **12 new fingerprint
rows and 12 checklist flips**, no unrelated drift. Each family record cites the same refresh.

## Independent review

Round 1 on frozen bundle `2f80f4c398000517fa0d9389e2a1d226daf04d9b7f829bc1ca5b20d93d02f626`
approved the family for reviewed semantics with no blocking defects and no missing required
evidence. Accepted non-blocking nits, fixed without a semantic change:

- Divine Favor's RON comment now cites the pinned 2014-07-18 illegal-target ruling.
- Grafted Identity's map no longer cites the shared pump loop, which excludes it; its dedicated
  hardest scenario remains the evidence.
- The family applicability sentence now distinguishes RON comments from the scenario-test header and
  includes CR 119.3.
- Tricks of the Trade's RON comment no longer cites the layer-6 keyword rule for a blocking
  restriction.

Because the corrections are comments, attribution and map descriptions only, no delta review was
requested. The final post-nit bundle is `16a439aedd0747cdbe1b46c5bfb0ac011e04938b342da664ac5d1ac006fc8a26`.

## MTG applicability

Commander-legal. CR 115.1/115.3, 118.8, 119.3, 303.4a, 400.7, 509.1b, 601.2f-h, 603.6a, 608.2b,
613.1b, 613.4c, 702.35a-d and 704.5m are cited in the RON comments and the scenario-test header and
are exercised by the named scenarios.
No client, networking, privacy or physical-identity surface changed, so manual/GUI acceptance is
**N/A**; actual-card engine scenarios are the applicable evidence.
