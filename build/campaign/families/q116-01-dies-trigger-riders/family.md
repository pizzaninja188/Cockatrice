# queue-v116 family 01 — dies trigger riders

Four artifact creatures and one Human Scout whose shared typed entry is `WhenSelfDies` plus exactly
one shipped rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | q116-01-dies-trigger-riders |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v116/` |
| Batch | queue-v116, one consolidated gate covering families 01–03 (12 cards) |
| Gate | `verify-a16b4134-d2fd-4c43-910f-5e7f5bc0a9c4` exit 0; 12,870 tests passed, 0 failed |
| Status | **verified** — round 1 approved; batch gate exit 0 |

## Cards

| Card | Oracle ID | Cost | Type | Body | Rider |
|---|---|---|---|---|---|
| Junk Diver | `08c595da-9305-42a9-b72f-5ccc546edc01` | `{3}` | Artifact Creature — Bird | 1/1 | another target artifact card from your graveyard to your hand; Flying |
| Workshop Assistant | `319ee221-bace-41e9-b386-6b528bd780c1` | `{3}` | Artifact Creature — Construct | 1/2 | another target artifact card from your graveyard to your hand |
| Byway Courier | `e186cc6f-8c11-4475-a704-0b4c3a9eade9` | `{2}{G}` | Creature — Human Scout | 3/2 | investigate |
| Filigree Crawler | `f74095aa-232f-432e-a899-86e9463ab5be` | `{4}` | Artifact Creature — Insect | 2/2 | create a 1/1 colorless Thopter artifact creature token with flying |
| Runed Servitor | `4e5e81e1-ab47-4f08-9c42-dba0adc5cf9a` | `{2}` | Artifact Creature — Construct | 2/2 | each player draws a card |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v116/families/01-dies-trigger-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 1 / 3 / 0 / 0**.

| Ruling | Disposition |
|---|---|
| Workshop Assistant 2020-11-10: another artifact card put into the graveyard at the same time can be targeted | **EXERCISED** by `q116_dies_workshop_assistant_can_target_an_artifact_that_dies_at_the_same_time` (Wrath of God kills both artifact creatures; the Ornithopter is chosen and returned) |
| Byway Courier 2016-04-08: a Clue cannot be sacrificed to pay multiple costs | **N/A** — Byway Courier only creates a Clue; no Clue sacrifice cost is printed on this card |
| Byway Courier 2016-04-08: "a Clue" means any Clue artifact | **N/A** to this card's own text; the created token is the registry Clue exercised by the scenario |
| Byway Courier 2016-04-08: Clue is an artifact type | **N/A** — the token identity is the shipped registry Clue; no type interaction is printed here |

## The stable typed shape

`TriggerCondition::WhenSelfDies` on the source with one resolution and no other rules text except
Junk Diver's printed `Flying`. Junk Diver and Workshop Assistant use Myr Retriever's
`MoveGraveyardCards(filter: excluded_objects: [Source], card Artifact, destination Hand)` with one
mandatory graveyard target. Byway Courier uses Cold Case Cracker's `Investigate(count: 1)`.
Filigree Crawler uses Thopter Mechanic's `CreateTokens(token: "thopter_c_1_1_flying", count: 1)`.
Runed Servitor uses Friendly Teddy's `Draw(who: EachPlayer, count: 1)`.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Junk Diver | Myr Retriever | Cost `{3}`; printed 1/1 flier; the only family member with a keyword line | `q116_dies_canary_hardest_junk_diver_returns_another_artifact_card`, `q116_dies_junk_diver_stale_target_returns_nothing` |
| Workshop Assistant | Myr Retriever | Cost `{3}`, printed 1/2; exercises the simultaneously-dying ruling | `q116_dies_workshop_assistant_can_target_an_artifact_that_dies_at_the_same_time` |
| Byway Courier | Cold Case Cracker | Green Human Scout 3/2; no flying | `q116_dies_byway_courier_investigates_under_its_controller` |
| Filigree Crawler | Thopter Mechanic | Artifact Insect 2/2; dies trigger is the only ability | `q116_dies_filigree_crawler_creates_one_flying_thopter` |
| Runed Servitor | Friendly Teddy | Artifact Construct 2/2; symmetric draw is the only ability | `q116_dies_canary_simplest_runed_servitor_draws_for_each_player` |

Reused evidence: the analogues own the trigger, target and resolution primitives. This family adds
the actual card identities, bodies, riders and source/target scopes. No family card uses a new
primitive or composition.

Gaps: no engine, protobuf, relay or client change.

## Canaries and ordering

- Simplest: **Runed Servitor** — untargeted symmetric dies draw.
- Hardest: **Junk Diver** — source-excluding graveyard targeting with a printed keyword line and a
  stale-target path.

## Intended red, then green

- **Focused red before any family RON existed:** `q116_` — 17 of 17 scenarios failed with the
  twelve queue-v116 RONs absent; most fail directly with `MissingCard` and the rest are downstream
  panics.
- **Formal red on the final bytes with all twelve queue-v116 RONs absent:**
  `evidence/red-scenario-all-ron-absent.log` — **17 of 17** scenarios failed; Cargo exited 101.
  `evidence/red-registry-all-ron-absent.log` — **4 of 5** registry tests failed (the fingerprint
  test already had refreshed rows; its pre-refresh red is
  `evidence/red-registry-before-metadata.log`, 1 failed). All RONs were restored byte-identically.
- **Green on the same restored bytes:** `evidence/full-green-scenario.log` (17 passed, exit 0) and
  `evidence/full-green-registry.log` (5 passed, exit 0). Per-family green:
  `evidence/green-dies-canaries.log` (2 passed) and `evidence/green-dies-family.log` (6 passed).

## Probes run

| Probe | Observed red |
|---|---|
| Runed Servitor `Draw(who: EachPlayer)` → `Controller` | canary failed on the opponent's hand count (`evidence/probe-dies-runed-each-player.log`) |
| Junk Diver `excluded_objects: [Source]` → `[]` | canary failed because the source became a legal target (`evidence/probe-dies-junk-source-exclusion.log`) |

## Tests

- `tricerules-core/tests/scenario/q116_batch_a.rs` — six family-01 scenarios: Runed Servitor canary,
  Junk Diver canary, Workshop Assistant simultaneous death, Junk Diver stale target, Byway Courier
  Clue ownership, Filigree Crawler token identity.
- `tricerules-cards/tests/q116_batch_a.rs` — the dies-shape registry test, batch identity test and
  fingerprint test.

## Presentation

| Card | Lines | Paths |
|---|---|---|
| Junk Diver | 2 | `/faces/0/keywords`; `/faces/0/triggered_abilities/0` |
| Workshop Assistant | 1 | `/faces/0/triggered_abilities/0` |
| Byway Courier | 1 | `/faces/0/triggered_abilities/0` |
| Filigree Crawler | 1 | `/faces/0/triggered_abilities/0` |
| Runed Servitor | 1 | `/faces/0/triggered_abilities/0` |

No `Fallback` and no fragment selector. Presentation audit reported `problems: 0`.

## Fingerprints

One refresh (`build/verification-logs/card-data-8ccae65b-b80b-422f-badd-46777c648d20/`): 12 new
fingerprint rows and 12 checklist flips across the batch, no unrelated drift. Each family record
cites the same refresh.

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

- family introduction now says four artifact creatures plus one Human Scout;
- focused-red wording now states "RONs absent" and distinguishes direct `MissingCard` failures from
  downstream panics;
- Byway Courier's RON comment now matches the three pinned Clue rulings;
- Junk Diver and Workshop Assistant review maps gained the `GraveyardOwner::Controller` and
  `ZoneCardFilter.card_type` navigation hints;
- the Workshop Assistant scenario now asserts its own source exclusion rather than relying on the
  Junk Diver canary.

Deferred non-blocking nit: the family does not add a separate zero-creature board test beyond the
missing-payment rejection path, because the only printed mandatory cost is already asserted.

## MTG applicability

Commander-legal. CR 111.10f/701.16a (investigate), 115.1d/603.3d (trigger target), 121.1/121.2c
(draw and turn order), 400.7e (new object), 603.10a (dies trigger looks back in time), 608.2b
(stale target) and 702.9a-b (Flying) are cited in the RON comments or scenario header. No client,
networking, privacy or physical-identity surface changed, so manual/GUI acceptance is **N/A**;
actual-card engine scenarios are the applicable evidence.
