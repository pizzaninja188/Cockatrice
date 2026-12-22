# queue-v116 family 03 — artifact entry draw

Three artifacts whose shared typed entry is `WhenSelfEntersBattlefield` plus one draw, each adding
shipped artifact riders.

## Delivery summary

| Item | Value |
|---|---|
| Family | q116-03-artifact-entry-draw |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v116/` |
| Batch | queue-v116, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-a16b4134-d2fd-4c43-910f-5e7f5bc0a9c4` exit 0; 12,870 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Riders |
|---|---|---|---|---|
| Arcum's Astrolabe | `ec463bde-dadf-4044-8e41-71338fd4d62f` | `{S}` | Snow Artifact | entry draw; `{1}, {T}`: add one mana of any color |
| Golden Egg | `25977c02-e2d4-4afd-b12d-37ce4d58f453` | `{2}` | Artifact — Food | entry draw; `{1}, {T}, Sacrifice`: any color; `{2}, {T}, Sacrifice`: gain 3 life |
| Spare Supplies | `088fb5dc-65eb-42bf-8a32-76fa6b79b79f` | `{2}` | Artifact | enters tapped; entry draw; `{2}, {T}, Sacrifice`: draw a card |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v116/families/03-artifact-entry-draw/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 4 / 0**.

| Ruling | Disposition |
|---|---|
| Golden Egg 2024-11-08: do not eat the cards | **N/A** — flavor ruling with no rules content |
| Golden Egg 2024-11-08: Food is an artifact type, never a creature type | **EXERCISED** structurally — the face prints `Artifact — Food`; the subtype grants no rules of its own (CR 205.3) |
| Golden Egg 2024-11-08: "a Food" means any Food artifact, not only a token | **N/A** — Golden Egg's own abilities sacrifice only themselves (`SacrificeSelf`); no "sacrifice a Food" cost is printed |
| Golden Egg 2024-11-08: a Food cannot be sacrificed to pay multiple costs | **N/A** — each of the two sacrifice abilities is a separate activation and no ability combines them |

## The stable typed shape

An artifact `WhenSelfEntersBattlefield` trigger with `Draw(count: 1)`, plus independently shipped
activated/static riders. Arcum's Astrolabe copies Energy Refractor's entry draw and any-color ability
with the reviewed `{S}` cost contract from Chilling Shade. Golden Egg copies Energy Refractor's entry
draw, Chromatic Star's sacrifice-for-any-color mana ability and Nutrient Block's
sacrifice-for-three-life ability. Spare Supplies copies Charcoal Diamond's enters-tapped
replacement, Energy Refractor's entry draw and Letter of Acceptance's sacrifice-to-draw ability.
`{S}` is the same typed `ManaSymbol::S` contract already exercised by the snow suite.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Arcum's Astrolabe | Energy Refractor + Chilling Shade | Snow supertype; printed `{S}` cost; `{1}, {T}` any-color ability; reminder line is not an ability | `q116_artifact_canary_hardest_arcums_astrolabe_is_paid_with_snow_mana`, `q116_artifact_arcums_astrolabe_adds_one_mana_of_any_color` |
| Golden Egg | Energy Refractor + Chromatic Star + Nutrient Block | Food subtype; two separate sacrifice abilities at different costs | `q116_artifact_golden_egg_offers_its_two_printed_sacrifice_abilities` |
| Spare Supplies | Charcoal Diamond + Energy Refractor + Letter of Acceptance | Enters-tapped replacement plus two artifact abilities | `q116_artifact_canary_simplest_spare_supplies_enters_tapped_and_draws`, `q116_artifact_spare_supplies_sacrifices_to_draw` |

Reused evidence: the analogues own the entry trigger, mana abilities, sacrifice costs, life gain,
draw and enters-tapped replacement. This family adds the actual identities, costs, bodies and
rider combinations. No family card uses a new primitive or composition.

Gaps: no engine, protobuf, relay or client change. The `{S}` payment path is exercised by the snow
suite and by the Astrolabe scenario.

## Canaries and ordering

- Simplest: **Spare Supplies** — enters tapped plus an entry draw.
- Hardest: **Arcum's Astrolabe** — printed `{S}` cost plus the any-color mana ability.

## Intended red, then green

- **Focused red before any family RON existed:** `q116_` — 17 of 17 scenarios failed with the
  twelve queue-v116 RONs absent; most fail directly with `MissingCard` and the rest are downstream
  panics.
- **Formal red on the final bytes with all twelve queue-v116 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **17 of 17** failed; Cargo exited 101.
  `evidence/red-registry-all-ron-absent.log` — **4 of 5** failed (pre-refresh fingerprint red:
  `evidence/red-registry-before-metadata.log`). All RONs restored byte-identically.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (17 passed, exit 0) and
  `evidence/full-green-registry.log` (5 passed, exit 0). Per-family green:
  `evidence/green-artifact-canaries.log` (2 passed) and `evidence/green-artifact-family.log`
  (5 passed).

## Probes run

| Probe | Observed red |
|---|---|
| Spare Supplies entry `Draw(count: 1)` → `count: 2` | canary failed on the hand count (`evidence/probe-artifact-supplies-draw.log`) |
| Arcum's Astrolabe `mana_cost: "{S}"` → `"{2}"` | canary failed because the staged single snow mana could not pay `{2}` (`evidence/probe-artifact-astrolabe-snow-cost.log`) |

## Tests

- `tricerules-core/tests/scenario/q116_batch_a.rs` — five family-03 scenarios: Spare Supplies
  canary, Spare Supplies sacrifice draw, Astrolabe canary `{S}` payment, Astrolabe any-color
  ability, Golden Egg's two abilities.
- `tricerules-cards/tests/q116_batch_a.rs` — the artifact shape registry test, batch identity test
  and fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Arcum's Astrolabe | 1–3 | `/faces/0/mana_cost` (reminder line); `/faces/0/triggered_abilities/0`; `/faces/0/activated_abilities/0` |
| Golden Egg | 1–3 | `/faces/0/triggered_abilities/0`; `/faces/0/activated_abilities/0..1` |
| Spare Supplies | 1–3 | `/faces/0/static_abilities/0`; `/faces/0/triggered_abilities/0`; `/faces/0/activated_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit reported `problems: 0`.

## Fingerprints

The shared queue-v116 refresh (`build/verification-logs/card-data-8ccae65b-b80b-422f-badd-46777c648d20/`)
added the three family rows and checklist flips, no unrelated drift.

## Batch gate

`verify-a16b4134-d2fd-4c43-910f-5e7f5bc0a9c4` exit 0 on the frozen final tree
(`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`). **12,870 tests passed,
0 failed** across 21 test suites, including CardData, the dependency boundary, all five package
format checks, all-target Clippy and the full Rust suite. This is the queue-v116 consolidated gate
covering `01-dies-trigger-riders..03-artifact-entry-draw` (12 cards). No engine, protobuf, relay or
client file changed. Product commit `9b078273b`; remote `9b078273b90893d29ccb8d8628911a5ea2bb41cc`.

## Independent review

Round 1 on bundle `467b24b9252ab509fb1413c5d2ae0b1f0d1b0af5be7b0588eeb9c2d8ce3f0ff4`
approved the family with **no blocking defects**. Accepted evidence nits were fixed (evidence and
clerical only; no round 2 review required):

- focused-red wording now states "RONs absent" and distinguishes direct `MissingCard` failures from
  downstream panics;
- the Astrolabe keyword assertion was written as `assert!(!...)` to satisfy the Clippy gate;
- probe and formal-red logs were regenerated against the final test bytes.

Deferred non-blocking notes: the Astrolabe canary proves the positive snow-mana payment and the
existing `issue_516_snow_mana` suite owns the non-snow rejection; the any-color shape asserts all
five options while the scenarios sample one color per card.

## MTG applicability

Commander-legal. CR 107.4h (`{S}` paid only by mana from a snow source), 205.4g (snow supertype),
603.6a (entry trigger), 605.1a/605.3b (mana abilities), 614.1d/614.12 (enters tapped), 121.1 (draw),
118.3 (tap cost), 119.3 (life gain) and 701.21 (sacrifice) are cited in the RON comments or scenario
header. No client, networking, privacy or physical-identity surface changed, so manual/GUI
acceptance is **N/A**; actual-card engine scenarios are the applicable evidence.
