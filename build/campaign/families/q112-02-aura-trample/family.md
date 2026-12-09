# queue-v112 family 02 — Aura trample

Three Auras whose shared typed entry is an attached modifier carrying a printed power bonus and
`Trample`; each adds exactly one shipped Aura rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-aura-trample |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v112/` |
| Batch | queue-v112, one consolidated gate covering families 01–03 (10 cards) |
| Status | **verified** — round-1 approval with accepted evidence nits, batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Rider |
|---|---|---|---|
| Audacity | `4eb8d877-ee46-4bbe-99da-fee9e238ca58` | `{G}` | +2/+0 and trample; draw when put into a graveyard from the battlefield |
| Setessan Training | `3ff3b9c4-80ec-44d9-99ec-6fea3a86468b` | `{1}{G}` | +1/+0 and trample; draw when it enters |
| Yavimaya's Embrace | `d5cb0370-a6f0-40c0-8b8f-553fca23778d` | `{5}{G}{U}{U}` | +2/+2 and trample; control the enchanted creature |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v112/families/02-aura-trample/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 1 / 0**.

| Ruling | Disposition |
|---|---|
| Audacity 2022-10-14: an Aura whose target is illegal on resolution is put into the graveyard from the stack, so its last ability does not trigger | **EXERCISED** by `q112_aura_trample_fizzled_auras_do_not_trigger` — Audacity is cast, its target is destroyed in response, the Aura lands in the graveyard and the hand count drops by exactly the two cast cards (no draw) |
| Setessan Training 2020-06-23: if the target is illegal on resolution the Aura does not enter, so its entry ability does not trigger | **EXERCISED** by the same scenario — Setessan Training is cast, its target is destroyed in response, the Aura lands in the graveyard and no draw occurs |
| Yavimaya's Embrace: no card-specific ruling | **N/A** — none exists |

## The stable typed shape

`spell_effect: [AuraAttach]` plus a `StaticAbilityDef::AttachedModifier` whose `delta_power` is the
printed value, `delta_toughness` is 0 or 2, and `keywords: [Trample]`. Audacity adds exactly one
`WhenSelfDies` draw; Setessan Training adds exactly one `WhenSelfEntersBattlefield` draw and restricts
the attach to a creature you control; Yavimaya's Embrace adds exactly one `ControlsAttached` static.
A definition that merged the rider into the pump or dropped the trample fails
`q112_aura_trample_maps_definitions`.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Audacity | Savage Hunger (pump + trample) + Reach for the Sky (self-graveyard draw) | One-mana Aura; +2/+0 | `q112_aura_trample_audacity_pumps_and_draws_when_it_leaves`, `q112_aura_trample_fizzled_auras_do_not_trigger`, `…each_member_pumps…` |
| Setessan Training | Savage Hunger + Chosen by Heliod (entry draw) | Restricted attach to a creature you control | `q112_aura_trample_canary_simplest_setessan_training`, `…fizzled_auras…`, `…each_member_pumps…` |
| Yavimaya's Embrace | Control Magic (control) + Savage Hunger (pump + trample) | Eight-mana Aura; +2/+2 | `q112_aura_trample_yavimayas_embrace_controls_and_restores`, `…each_member_pumps…` |

Reused evidence: Epic Proportions owns the attached pump + trample shape; Control Magic owns control
and restoration; Reach for the Sky owns the fizzle rule for a battlefield-to-graveyard trigger;
Chosen by Heliod owns the entry draw. This family adds each actual card's pump values and rider
composition.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Setessan Training** — restricted attach, one entry draw, printed +1/+0 and trample.
- Hardest: **Yavimaya's Embrace** — control changes at layer 2 while the same Aura also applies a
  layer-7c pump and a layer-6 keyword, and control must revert when the Aura leaves.

## Intended red, then green

- **Red on the final frozen bytes** with all ten queue-v112 RONs absent:
  `build/campaign/queue-v112/evidence/red-scenario-all-ron-absent.log` — **13 of 13** scenarios
  failed, exit **101**; `red-registry-all-ron-absent.log` — **5 of 5** registry tests failed, exit
  **101**. No vacuous pass.
- **Green on the same bytes:** `green-scenario.log` (13 passed, exit **0**) and
  `green-registry.log` (5 passed, exit **0**). The ten RONs were restored byte-identically between
  the red and green runs (md5 compared).

## Probes run

| Probe | Observed red |
|---|---|
| Audacity `delta_power: 2 → 3` | `q112_aura_trample_each_member_pumps_and_grants_trample` failed with effective power 5 where the printed +2 expects 4 (`probe-aura.log`) |

## Tests

- `tricerules-core/tests/scenario/q112_batch_a.rs` — five aura scenarios:
  `q112_aura_trample_canary_simplest_setessan_training`,
  `q112_aura_trample_each_member_pumps_and_grants_trample`,
  `q112_aura_trample_audacity_pumps_and_draws_when_it_leaves`,
  `q112_aura_trample_fizzled_auras_do_not_trigger`,
  `q112_aura_trample_yavimayas_embrace_controls_and_restores`.
- `tricerules-cards/tests/q112_batch_a.rs` — `q112_aura_trample_maps_definitions` plus the shared
  identity and fingerprint guards.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Audacity | 1, 2, 3 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/triggered_abilities/0` |
| Setessan Training | 1, 2, 3 | `/faces/0/spell_effect/0`, `/faces/0/triggered_abilities/0`, `/faces/0/static_abilities/0` |
| Yavimaya's Embrace | 1, 2, 3 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0`, `/faces/0/static_abilities/1` |

No `Fallback` and no fragment selector. The fingerprint guard pins the normalized Oracle text.

## Fingerprints

The ten queue-v112 cards were added by one refresh
(`build/verification-logs/card-data-4d47c547-8867-44dd-8e56-570deaf84939/`): **10 new fingerprint
rows** and **10 checklist flips** in `CARDS.md`, with no unrelated drift.

## Review

- **Round 1** (frozen `review-bundle-r1`, bundle `bb0bc769…82d8`): **APPROVED** with no blocking
  defects. Evidence-only nits were accepted and applied: the family-record wording was corrected,
  the review maps now cite the shared identity guard, the Audacity comment no longer cites an absent
  entry trigger, and the probe log was regenerated on the final formatted bytes. No card semantics
  changed, so no delta review was requested.
- `check-card-evidence.ps1` passed on 3,837 direct-RON maps and their executable test references.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData -CardsXml
build/campaign/source/cards-validation.xml`) ran **once for the whole queue-v112 batch** on the
final reviewed bytes:

- Gate `verify-9038c47a-ec4a-42ef-912f-d688a7fa2b65`, **Status Pass, ExitCode 0**.
- Batch `queue-v112` consolidated: this family plus the other two queue-v112 families, 10 cards.
- Verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
  package format checks, `cargo clippy --all-targets -- -D warnings` and the full Rust suite.
- **12,777 tests passed, 0 failed**, including all 18 `q112_batch_a` test names (13 scenario tests
  and 5 registry tests).
- `scripts/check-card-evidence.ps1` also passed: 3,837 direct-RON review maps and their executable
  test references.
- Product commit `c1bb6a38a`; remote `c1bb6a38a41bf0e7b43f3b206276894f5298535b`.
- No engine, protobuf, relay or client file changed.
