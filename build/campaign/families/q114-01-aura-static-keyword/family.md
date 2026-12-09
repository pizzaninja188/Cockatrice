# queue-v114 family 01 — Aura static keyword

Four Auras whose shared typed entry is `AuraAttach` plus one `AttachedModifier` static keyword
grant, each with at most one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q114-01-aura-static-keyword |
| Cards | 4 |
| Band | simple single-primitive cohort (3–10) |
| Queue | `build/campaign/queue-v114/` |
| Batch | queue-v114, one consolidated gate covering families 01–03 (13 cards) |
| Gate | `verify-b6f8379d-4745-409c-980c-85aeb2464f42` exit 0; 12,829 tests passed, 0 failed (queue-v114 batch covering families 01–03) |
| Status | **verified** — round 2 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Grant | Rider |
|---|---|---|---|---|---|
| Angelic Gift | `e5e04968-d9b7-4bd5-b826-be9502360cd3` | `{1}{W}` | Enchantment — Aura | flying | entry: draw a card |
| Battle Mastery | `a06c7c1a-8534-40fb-8bb8-59f8f2530567` | `{2}{W}` | Enchantment — Aura | double strike | none |
| Diplomatic Immunity | `f1a3153c-0200-4ff2-b7d5-48d23920bb3c` | `{1}{U}` | Enchantment — Aura | shroud | the Aura itself has shroud |
| Robe of Mirrors | `093a20e5-ff14-41c7-b16c-1f745ddf6942` | `{U}` | Enchantment — Aura | shroud | none |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v114/families/01-aura-static-keyword/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **1 / 1 / 1 / 1**.

| Ruling | Disposition |
|---|---|
| Angelic Gift 2020-11-10: an illegal target prevents the Aura from resolving or entering, so its entry ability does not trigger | **EXERCISED** by `q114_aura_stale_target_does_not_enter_or_draw` (the creature is moved to the graveyard in response; library unchanged) |
| Battle Mastery 2014-07-18: a creature that loses double strike after the first-strike damage step does not deal regular damage | **N/A** — this card only grants the keyword; the family never removes it mid-combat |
| Diplomatic Immunity 2004-10-04: shroud applies only once the Aura is on the battlefield, so it can be targeted while on the stack | **EXERCISED** by `q114_aura_own_shroud_does_not_apply_on_the_stack` (Counterspell targets the Aura spell) |
| Robe of Mirrors 2010-08-15: shroud does not remove already-attached Auras and does not stop other effects from moving an Aura onto the creature | **N/A** — no family scenario moves an Aura onto a creature after resolution |

## The stable typed shape

`spell_effect: [AuraAttach()]` plus one `StaticAbilityDef::AttachedModifier { keywords: [...] }`.
Angelic Gift additionally carries the shipped `WhenSelfEntersBattlefield` → `Draw(count: 1)`
trigger, and Diplomatic Immunity carries the face-level `keywords: [Shroud]` as well as the
attached grant. Shipped analogues: Alexi's Cloak (attached shroud), Flight/Buoyancy (attached
flying), Twinblade Blessing (attached double strike), Cartouche of Knowledge (Aura entry draw) and
Argothian Enchantress (face-level shroud).

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Angelic Gift | Cartouche of Knowledge (entry draw Aura) + Flight (flying grant) | Cost `{1}{W}`; attaches to any creature rather than only a creature you control; no +1/+1 counter | `q114_aura_canary_angelic_gift_draws_and_grants_flying`, `q114_aura_stale_target_does_not_enter_or_draw` |
| Battle Mastery | Twinblade Blessing | Cost `{2}{W}`; no flash | `q114_aura_keyword_grants_match_printed_text`, `q114_aura_grants_end_when_the_aura_leaves` |
| Diplomatic Immunity | Alexi's Cloak (attached shroud) + Argothian Enchantress (face shroud) | Cost `{1}{U}`; no flash; the Aura itself has shroud | `q114_aura_keyword_grants_match_printed_text`, `q114_aura_own_shroud_does_not_apply_on_the_stack`, `q114_aura_own_shroud_blocks_targeting_on_battlefield` |
| Robe of Mirrors | Alexi's Cloak without flash | Cost `{U}` | `q114_aura_shroud_prevents_targeting`, `q114_aura_keyword_grants_match_printed_text` |

Reused evidence: Alexi's Cloak owns the attached shroud grant and the shroud-blocks-targeting path;
Flight owns the flying grant; Twinblade Blessing owns the double-strike grant; Cartouche of
Knowledge owns the Aura entry draw. This family adds each actual card's printed values and the
face-level shroud on Diplomatic Immunity.

Gaps: no new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Angelic Gift** — one entry draw plus one attached flying grant.
- Hardest: **Diplomatic Immunity** — face-level shroud on the Aura plus the attached shroud grant,
  with both the while-on-the-stack targeting path and the on-battlefield rejection path.

## Intended red, then green

- **Canary red:** `build/campaign/queue-v114/evidence/probe-aura-angelic-gift-draw.log` — the entry
  draw was temporarily changed to two; the canary failed on the exact hand/library assertion, then
  the RON was restored with md5 `OK`.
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
| Angelic Gift entry draw `1 → 2` | canary failed: the hand/library sizes separate one draw from two (`probe-aura-angelic-gift-draw.log`) |

## Tests

- `tricerules-core/tests/scenario/q114_batch_a.rs` — seven family-01 scenarios.
- `tricerules-cards/tests/q114_batch_a.rs` — family-01 registry shape test, batch identity and
  fingerprint tests.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Angelic Gift | 3 | `/faces/0/spell_effect/0`, `/faces/0/triggered_abilities/0`, `/faces/0/static_abilities/0` |
| Battle Mastery | 2 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0` |
| Diplomatic Immunity | 3 | `/faces/0/spell_effect/0`, `/faces/0/keywords`, `/faces/0/static_abilities/0` |
| Robe of Mirrors | 2 | `/faces/0/spell_effect/0`, `/faces/0/static_abilities/0` |

No `Fallback` and no fragment selector. `update-card-data.ps1 -Mode Check` passes every map and the
fingerprint table.

## Fingerprints

The thirteen queue-v114 cards were added by one refresh
(`build/verification-logs/card-data-0391f661-83cc-4750-be91-231c58decc9d/`): **13 new fingerprint
rows and 13 checklist flips**, no unrelated drift. Each family record cites the same refresh.

## Independent review

Round 1 on frozen bundle `24d6c7f64833ebfffdbe3341f74c2854feb4c49eed292de7aa0a24195e759699`
raised two blocking test-shape defects: the registry test did not pin the `AuraAttach` target and did
not pin the empty face keywords on Angelic Gift, Battle Mastery and Robe of Mirrors. Both were fixed
by asserting the default `Creature`/`Any`/no-disjunction attach filter and the exact face-keyword
sets. Round 2 on frozen bundle
`9280b3a939d57c7651820b26c87140c5367a74ddea05ff764fcdfea39f510d65` approved the family for reviewed
semantics with no blocking defects.

Accepted non-blocking nits, fixed where cheap: Diplomatic Immunity's map no longer attributes the
Robe-only shroud test; its distinguishing-test row now names both own-shroud scenarios; the CR list
distinguishes RON-comment citations from scenario-header citations. Remaining evidence-only note:
the probe logs show the red failure but the md5 restoration was checked in the shell rather than
captured in the log; the formal all-RON-absent red and green logs on the final bytes are the
restoration evidence.

## MTG applicability

Commander-legal. CR 115.1/115.3, 121.1, 303.4a, 601.2c, 603.6a, 608.2b, 613.1f, 702.18 and
704.5m are cited in the RON comments or the scenario-test header; 115.1, 121.1, 303.4a, 603.6a, 608.2b,
613.1f and 702.18 are exercised by the named scenarios. CR 702.4/702.9 are presence-checked
grants rather than combat-exercised, and 704.5m (unattached Aura cleanup) is **N/A** — no scenario
puts an Aura into the graveyard because its attached creature left. No client, networking, privacy or physical-identity surface changed, so
manual/GUI acceptance is **N/A**; actual-card engine scenarios are the applicable evidence.
