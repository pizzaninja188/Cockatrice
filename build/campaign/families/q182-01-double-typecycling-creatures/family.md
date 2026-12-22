# q182-01-double-typecycling-creatures (4 cards)

## Selection

Queue-v182 family 1, four cards. The stable typed shape is two printed `source_zone: Hand`
activated abilities, each paying `{2}` and discarding the card as a cost, with
`SearchLibrary(filter: Some((required_subtypes: ["<LandType>"])), reveal: true)` (hand
destination, shuffle). Both abilities share the one printed comma-separated typecycling line;
printed Haste/Reach/Defender and the Artifact type are preserved where printed. No new typed
contract, engine, protobuf, relay or client change. This is the multi-clause 3–5 band.

Cards: Igneous Pouncer; Pale Recluse; Sanctum Plowbeast; Valley Rannet.

Revalidated by Oracle ID and printed name against the pinned bulk, live registry, maps,
`CARDS.md`, `queue-exclusions.txt`, `partial-cards.tsv` and `blocked.tsv`; see
`../../queue-v182/revalidation.tsv` (all `PASS`). Exact source JSON and pinned-ruling snapshots
live under `build/campaign/queue-v182/families/q182-01-double-typecycling-creatures/`. Pinned
inputs: bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Exact cards

| Oracle ID | Card | Mana | Type line | P/T | Oracle text | Pinned rulings |
|---|---|---|---|---|---|---|
| ee6f1ddb-6749-4394-b2b0-4d293376f1af | Igneous Pouncer | {4}{B}{R} | Creature — Elemental | 5/1 | Haste / Swampcycling {2}, mountaincycling {2} | 5 (2009-05-01 landcycling) |
| 488ca652-653b-4bb3-891c-874efdd418ff | Pale Recluse | {4}{G}{W} | Creature — Spider | 4/5 | Reach / Forestcycling {2}, plainscycling {2} | 5 (2009-05-01 landcycling) |
| ff3fae6e-d8a1-46b3-a6cc-fb4e8800ee68 | Sanctum Plowbeast | {4}{W}{U} | Artifact Creature — Beast | 3/6 | Defender / Plainscycling {2}, islandcycling {2} | 5 (2009-05-01 landcycling) |
| d0a3b261-3daf-4082-8bc5-e66326a6c382 | Valley Rannet | {4}{R}{G} | Creature — Beast | 6/3 | Mountaincycling {2}, forestcycling {2} | 5 (2009-05-01 landcycling) |

## Rules and clauses

CR 702.29a-c and 702.29e-f (landcycling is a hand-zone activated cycling ability that discards
the card and searches the library instead of drawing), 118.3 (discard as cost), 701.23/701.24
(search and shuffle), 702.3 (Defender), 702.10a-b (Haste), 702.17 (Reach), 601.2f (printed cost)
and 514.2 (cleanup). Each card has five pinned 2009-05-01 landcycling rulings:

- **Any matching land type including nonbasic, and may decline:** **EXERCISED** for both
  abilities of all four cards by
  `q182_double_typecycling_both_abilities_find_basic_and_nonbasic_lands_without_drawing` (only
  the matching basic and nonbasic are candidates; wrong basic excluded; both basic and nonbasic
  selections reach hand; found card is publicly `CardsRevealed`; successful search emits the
  library shuffle log) and
  `q182_double_typecycling_cards_may_decline_and_shuffle_without_drawing` (empty selection
  accepted, matching card stays in library, no card revealed, shuffle log emitted, no draw).
- **Only one landcycling ability at a time; name the ability when activating:**
  **EXERCISED** by two separate `source_zone: Hand` activated abilities per card and by
  `q182_double_typecycling_cards_reject_underfunded_and_invalid_zone_activations` (after the
  first activation discards the card as cost, the other hand ability is rejected; each ability
  has its own subtype filter and activation test).
- **Form of cycling but searches instead of drawing:** **EXERCISED** by exact `{2}` +
  `DiscardSelf` cost, self moving to graveyard, spells-cast count unchanged, hand replacing
  discarded card only when finding, library decreasing by exactly one when finding and staying
  the same when declining, public reveal of the found card and library shuffle on successful
  find, and no draw in the finding/decline tests. The first half of the pinned ruling (“any
  ability that triggers on a card being cycled also triggers on a card being landcycled”) is
  **EXERCISED** by
  `q182_landcycling_discard_triggers_a_shipped_cycle_or_discard_observer`: Hekma Sentinels
  (“Whenever you cycle or discard a card, ...”) is on the battlefield while each landcycling
  ability discards the card as cost, creating exactly one discard trigger, pumping Hekma
  Sentinels once before the search resolves. The stopper half is **N/A**: no shipped card
  implements a cycling-specific or global hand-zone activated-ability prohibition (the
  implemented `ProhibitActivatedAbilities` is attached-permanent/battlefield-only).
- **Exact printed cost, body, types and printed keywords:** **EXERCISED** by
  `q182_double_typecycling_cards_cast_at_exact_printed_costs_and_characteristics` and
  `q182_double_typecycling_keywords_have_printed_combat_behavior`: Igneous Pouncer `{4}{B}{R}`
  5/1 Haste attacks the turn it is cast; Pale Recluse `{4}{G}{W}` 4/5 Reach blocks a flyer;
  Sanctum Plowbeast `{4}{W}{U}` Artifact Creature Beast 3/6 Defender cannot attack; Valley
  Rannet `{4}{R}{G}` 6/3 Beast. All exact cast costs debit all given mana; underfunded casts
  and battlefield-zone activations reject atomically
  (`q182_double_typecycling_cards_reject_underfunded_and_invalid_zone_activations`).
- **Presentation line:** both hand abilities map to the single printed comma-separated
  typecycling line (`OracleLines([2])` for Igneous/Pale/Sanctum, `OracleLines([1])` for Valley),
  following the shipped Threefold Thunderhulk two-abilities-one-line precedent. The review map
  covers every Oracle line exactly once and includes both ability paths and effect paths.

## Stable typed shape and copy-from map

| Card | Copy from | Differences |
|---|---|---|
| Igneous Pouncer | Valley Rannet paired hand-zone landcycling + `Chartooth Cougar`/`Elvish Aberration` search shape | Printed `{4}{B}{R}` 5/1 Elemental, Haste, Swamp then Mountain subtype filters |
| Pale Recluse | Valley Rannet + reach field (Elite Cat Warrior landwalk field pattern) | Printed `{4}{G}{W}` 4/5 Spider, Reach, Forest then Plains subtype filters |
| Sanctum Plowbeast | Valley Rannet + Artifact/Defender keyword fields | Printed `{4}{W}{U}` Artifact Creature Beast 3/6, Defender, Plains then Island subtype filters |
| Valley Rannet | `Jennika, Bad Apple Big Sister` / `Alabaster Host Intercessor` Plainscycling hand ability paired twice | Printed `{4}{R}{G}` 6/3 Beast, Mountain then Forest subtype filters, one printed line shared by both abilities |

Both abilities on all four cards are structurally distinct hand-zone activations with
`Mana("{2}")` + `DiscardSelf` costs and `SearchLibrary` effects; the registry shape test pins
ability count, order, filters, destination, reveal/shuffle, empty targeting/program and keywords.
The review maps cover all normalized Oracle lines with typed ability/effect paths and reference
printed subtype symbols, and all four cards exercise the full search/decline/illegal paths.

## Canaries and tests

- Simplest canary: **Valley Rannet**
  (`q182_canary_double_typecycling_simplest_valley_rannet_cycles_for_mountain_or_forest`).
- Hardest canary: **Sanctum Plowbeast**
  (`q182_canary_double_typecycling_hardest_sanctum_plowbeast_defends_and_cycles_for_plains_or_island`).
- Family tests: `q182_double_typecycling_cards_cast_at_exact_printed_costs_and_characteristics`,
  `q182_double_typecycling_keywords_have_printed_combat_behavior`,
  `q182_double_typecycling_both_abilities_find_basic_and_nonbasic_lands_without_drawing`,
  `q182_double_typecycling_cards_may_decline_and_shuffle_without_drawing`,
  `q182_double_typecycling_cards_reject_underfunded_and_invalid_zone_activations`,
  `q182_landcycling_discard_triggers_a_shipped_cycle_or_discard_observer`.
- Registry:
  `mechanic_registry::q182_batch_a::q182_batch_identity_matches_the_pinned_bulk`,
  `mechanic_registry::q182_batch_a::q182_double_typecycling_cards_match_printed_shapes`,
  `mechanic_registry::q182_batch_a::q182_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence: canary red (`../../queue-v182/evidence/q182-red-canaries.log`, exit 101,
historical pre-definition run: all six canary identities failed before definitions; Valley
Rannet reported `Illegal("no such activated ability")`, others `MissingCard`); simplest green
(`q182-green-simplest-1.log`, exit 0, exact filtered 1/1); hardest green
(`q182-green-hardest-1.log`, exit 0, exact filtered 1/1); all six canaries green
(`q182-green-canaries.log`, exit 0, 6/6); focused scenario green (`scenario-tests.log`, exit 0,
34/34 across the three families); focused registry green (`registry-tests.log`, exit 0, 5/5
across the three families); preparation (`evidence-preparation.log`, exit 0) with workspace
formatting, canonical card IDs, card conformance, 39 exact focused tests, authoring lint with
`-D warnings`, 16 direct-RON maps, and idempotent metadata Refresh; metadata Refresh
(`metadata-refresh.log`, exit 0) added 16 fingerprint rows and 16 checklist flips plus the
implemented-count line with no unrelated fingerprint, fragment, exception or checklist drift.

## Presentation, privacy and acceptance

All line mappings are in the review maps; the two printed typecycling abilities share one
printed line. Land searches reveal only the found card on completion; opponent hand, library,
zones and life totals are preserved and the search choice is private. No new interactive,
networking, privacy or physical-identity surface changed beyond existing shared library-search
prompts and public revealed-card/zone display. Manual/GUI acceptance is **N/A** beyond existing
shared prompts and public zone/library display. MTG applicability: all four cards are
Commander-legal, normal single-face printed cards; current CR citations above govern their
mechanics and Oracle text is the card-specific authority.

## Review

Round 1 independent read-only review of frozen bundle
`round1-review-bundle-q182-01-double-typecycling-creatures`, SHA-256
`c7b367e1778e6bea9e30d5dfe4cd52fab3e3388e0f5953329a823f1053d68b5c`: **changes required** —
(1) the family record wrongly dispositioned the fifth landcycling ruling as having no shipped
cycling-trigger consumer; shipped Hekma Sentinels/Flameblade Adept/Grisly Survivor/Shadowstorm
Vizier implement `WheneverPlayerDiscardsCard`, so the trigger half is applicable and testable;
(2) successful-search scenarios did not assert public reveal of the found land or the shuffle
log (only flags/decline shuffle were covered). Two non-blocking wording nits were also noted
(keyword-test map text overclaimed cycling coverage; garbled registry assertion message).

Fixes applied: added
`q182_landcycling_discard_triggers_a_shipped_cycle_or_discard_observer` (Hekma Sentinels
observer triggers exactly once per landcycling discard, pumps once before the search resolves,
for every card and both abilities); captured completion batches in the finding test and
asserted `CardsRevealed` names exactly the chosen land plus the shuffle log; asserted no
`CardsRevealed` on decline; corrected the ruling disposition (trigger half exercised; stopper
half N/A because no shipped cycling-specific/global hand-zone prohibition exists, the
implemented `ProhibitActivatedAbilities` being attached-permanent/battlefield-only); corrected
map covers wording and the registry assertion message; reran all focused tests, maps,
formatting/lint and preparation (all PASS, 39 exact focused tests). Round 2 delta review of
delta bundle `round2-delta-review-bundle-q182-01-double-typecycling-creatures`, SHA-256
`1d4aa685494b7c1e75e3626d9d0b3c1e7088894c8eb46cc257249c69ba248b51`: **approved for reviewed
semantics**, no blocking defects or missing evidence. Accepted non-blocking wording nits were
fixed without another review: Sanctum Plowbeast keyword-fixture map cover no longer claims the
Artifact Creature type assertion belongs to the keyword test, and the `optional` flag assertion
message was clarified. Evidence-only corrections were rerun through preparation; no semantics
changed.

## Batch gate

`verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q182-01-double-typecycling-creatures`..`q182-03-keyword-only-creatures` (16 cards):
Git diff check, CardData Check and dependency boundary, every package format check, all-target
Clippy and the full Rust suite. **14,319 passed / 0 failed / 1 ignored across 21 suites** (the
14,280 q181 baseline plus 39 new q182 tests: 34 scenario, 5 registry). Logs:
`build/campaign/queue-v182/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-1d4b0024-0e11-4bb3-998b-cab81b6c401b/summary.json`. Product
commit `0af4809cbe138dd8ddfdc4a82b7d51afd61ba163`; remote `origin/card-campaign` matched that
SHA after the push.
