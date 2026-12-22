# q195-03-sacrifice-activated-utility (5 cards)

Queue-v195 family 3 (multi-clause composition, 5 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v195/families/q195-03-sacrifice-activated-utility/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl`. Revalidation record:
`build/campaign/queue-v195/revalidation.tsv` (5 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Cephalid Scout | 0ee042ce-7cb2-47a8-9a48-6ffc07ba07b3 | Flying / {2}{U}, Sacrifice a land: Draw a card. | `tricerules/tricerules-cards/data/cephalid_scout.ron`; `authoring/review-maps/cephalid_scout.json` |
| Dawntreader Elk | de6d0248-79f6-48df-bdca-8ce207b2ec08 | {G}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. | `.../data/dawntreader_elk.ron`; `.../review-maps/dawntreader_elk.json` |
| Dedicated Martyr | ca39af65-985d-4ab1-874b-9e8d3455c349 | {W}, Sacrifice this creature: You gain 3 life. | `.../data/dedicated_martyr.ron`; `.../review-maps/dedicated_martyr.json` |
| Font of Fortunes | 4aeaf1cd-7346-4492-847d-1c4dad14fafd | {1}{U}, Sacrifice this enchantment: Draw two cards. | `.../data/font_of_fortunes.ron`; `.../review-maps/font_of_fortunes.json` |
| Gibbering Barricade | c6106021-08ae-49c8-b32c-fdc7397522e7 | Defender / {2}{B}, Sacrifice a creature: You gain 1 life and draw a card. | `.../data/gibbering_barricade.ron`; `.../review-maps/gibbering_barricade.json` |

## Typed semantics and shipped analogues

- Cephalid Scout maps Flying (Blood-Toll Harpy/Bog Glider) and `{2}{U}` +
  `SacrificePermanent(filter: AnyPermanent You with permanent_types: [Land])` -> Draw 1 (Zuran
  Orb/Bog Glider's land-sacrifice cost filter; Alchemist's Apprentice's draw). CR 702.9a-b,
  602.1/602.2, 118.3, 701.21a, 121.1.
- Dawntreader Elk maps `{G}` + `SacrificeSelf` -> `SearchLibrary(BasicLand -> Battlefield
  tapped: true)` (Sakura-Tribe Elder's complete sacrifice-search shape with the printed `{G}`
  cost). CR 602.2b/113.7a, 302.6, 701.23a-b, 701.24, 118.3.
- Dedicated Martyr maps `{W}` + `SacrificeSelf` -> `GainLife(amount: 3)` (shipped sacrifice-self
  life-gain shape). CR 602.2b/113.7a, 118.3, 119.3, 701.21a.
- Font of Fortunes maps `{1}{U}` + `SacrificeSelf` -> `Draw(count: 2)` (Alchemist's Apprentice
  draw shape with two-card count). CR 602.1/602.2, 118.3, 701.21a, 121.1.
- Gibbering Barricade maps Defender (shipped keyword), `{2}{B}` +
  `SacrificePermanent(filter: Creature You)` -> `[GainLife(1), Draw(1)]` (Vampiric Rites's exact
  sacrifice-creature gain-life-draw shape). CR 702.3, 602.1/602.2, 118.3, 701.21a, 119.3, 121.1.
- Pinned ruling dispositions:
  - Gibbering Barricade 2022-09-09 (may sacrifice itself to its own ability): tested by
    activating the ability with the Barricade itself chosen as the sacrificed creature
    (`q195_gibbering_barricade_sacrifices_any_controlled_creature_including_itself`).
  - No other pinned rulings.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q195_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `q195_canary_sacrifice_simplest_dedicated_martyr`: casts as a 1/1 white Human Cleric, pays
  exact `{W}` and sacrifices itself to gain 3 life on resolution while the opponent stays at 20.
- `q195_canary_sacrifice_hardest_dawntreader_elk`: casts as a 2/2 Elk, pays exact `{G}` and
  sacrifices itself; actual library-search prompt excludes nonbasic Taiga, a chosen Island
  enters tapped under its owner, and the library shuffles.
- `q195_sacrifice_cards_cast_with_exact_characteristics_and_identity`: exact types, bodies,
  colors, and keywords for all five cards.
- `q195_cephalid_scout_sacrifices_only_a_controlled_land_and_draws_one`: Flying, exact `{2}{U}`
  and land cost, only-controller draw, rejection of nonland/opponent land/underfunded/missing
  blue activations, foreign activation with exact foreign mana and a foreign-controlled legal
  land, and resolution after Scout leaves.
- `q195_dawntreader_elk_requires_exact_cost_and_can_fail_to_find_and_still_shuffle`: failing to
  find finds nothing and still shuffles; zero-mana underfunded and wrong-color rejections;
  foreign activation with exact foreign green mana; graveyard source rejects with green mana
  available and preserves pool.
- `q195_dedicated_martyr_and_font_of_fortunes_exact_costs_and_effects`: exact color/cost
  rejection, zero-mana underfunded Martyr activation, sacrifice-before-resolution,
  controller-only life/draw counts, underfunded/foreign rejections with exact foreign mana.
- `q195_gibbering_barricade_sacrifices_any_controlled_creature_including_itself`: Defender,
  other-creature and self-sacrifice (2022-09-09 ruling), controller-only gain 1 and draw 1 with
  opponent life 20 asserted, noncreature/opponent-creature/underfunded rejections, foreign
  activation with exact foreign mana and a foreign-controlled creature, and resolution after
  source leaves.

Registry module `tricerules/tricerules-cards/tests/q195_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q195_batch_identity_matches_the_pinned_bulk`,
`q195_sacrifice_shapes`, `q195_cards_fingerprint_match_pinned_oracle_text`.
Total batch focused tests: 23 scenario + 5 registry = 28 (family contribution: 7 scenario + 3
registry plus shared batch underfunded coverage).

Focused evidence: red canary
`build/campaign/queue-v195/evidence/20261218-184926-246-q195-red-canary.log` (exit 101, six
canaries rejected with missing card data before RON admission); green canary
`build/campaign/queue-v195/evidence/20261218-185845-576-q195-green-canary.log` (exit 0);
post-fix scenario run
`build/campaign/queue-v195/evidence/20261218-190131-809-q195-scenario-tests.log` (exit 0, 22/22);
post-refresh registry `build/campaign/queue-v195/evidence/20261218-191426-272-q195-registry-tests.log`
(exit 0, 5/5); post-review-fix scenario
`build/campaign/queue-v195/evidence/20261218-194929-023-q195-scenario-tests-post-review-fix.log`
(exit 0, 23/23); post-review-fix registry
`build/campaign/queue-v195/evidence/20261218-195641-582-q195-registry-tests-post-review-fix.log`
(exit 0, 5/5); preparation
`build/verification-logs/prepare-card-batch-903a226b-0a79-4f12-aad1-8d74d8f6ab43` and
`build/verification-logs/card-evidence-5a5f17d8-5e72-44df-a2f9-8313285a6d57` (exit 0; all 28
focused tests, format, canonical IDs, conformance, authoring lint, 12 maps, Refresh idempotent).
Earlier preparation passes are retained:
`build/verification-logs/prepare-card-batch-4be37eda-41cd-4c36-921b-919f7573f546` and
`build/verification-logs/card-evidence-5b72a62b-06c6-4f39-8787-f9f012b7944d`
(the latter's first attempt failed on a missing `tokens: ["treasure"]` declaration in the Savvy
Profiteer map, corrected). Metadata Refresh diff: 12 fingerprint rows, 12 checklist flips,
implemented count 7215 -> 7227 full (8 partial unchanged); no unrelated drift.
`git diff --check` passed.

## Rulings / acceptance

All pinned rulings are dispositioned above. Rules surface reuses existing shared engine/activated-
cost/sacrifice/search/shuffle/draw/life-gain/Defender behavior; no new interactive, networking,
privacy or physical-identity path was added. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`5600f0eaf92c25c713b79515fe8d743763456eedac45a4714b3b30570b0be3c9`: **changes required** —
definitions, maps, identities and pinned ruling disposition were clean; foreign-control tests
were confounded by missing foreign mana/legal foreign sacrifice choices, Dawntreader Elk's
graveyard-source attempt did not isolate zone restriction from missing mana, Dawntreader Elk
and Dedicated Martyr lacked genuinely underfunded activation attempts, and Gibbering Barricade
lacked opponent-life assertions.
Fixes funded all foreign activations with exact foreign mana (and foreign-controlled legal
land/creature for Cephalid Scout and Gibbering Barricade), granted green mana for Elk's
graveyard-source rejection, added zero-mana underfunded attempts for Elk and Martyr, asserted
opponent life 20 in every Barricade resolution branch, added Cephalid Scout's map underfunded
fixture and Elk battlefield/control assertion, and reran focused/preparation checks green.
Round 2 delta reviewer bundle SHA-256
`4f25797775fca3a42fe274d2f55e673ed6bc1e7467dd9ddf65f7b1f04bcec1d7`: **approved for reviewed
semantics (delta)**, no blocking defects, missing evidence or optional nits.
Post-delta shared evidence (only q195-01 test fixture changed after delta):
`build/campaign/queue-v195/evidence/20261218-200810-992-q195-scenario-tests-post-delta-fix.log`
(exit 0, 23/23) and preparation
`build/verification-logs/prepare-card-batch-56a63d26-cdfe-47c4-87b7-f2ff4bb4055c` /
`build/verification-logs/card-evidence-bea308f6-c46b-4089-896f-70938013456b` (exit 0; all 28
exact tests, format, IDs, conformance, lint, 12 maps, idempotent Refresh).
The combined batch final gate passed on the unchanged committed tree
`22b93628db08cdc9983caf82ae4ad3c53f270ded` via `build/campaign/run-final-gate.sh`:
`verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2` PASS exit 0
(`build/campaign/queue-v195/evidence/gate-batch-v195.log` / `.exit`,
`build/verification-logs/verify-a2ae4d8d-3c64-4db8-9784-732c666c28e2/summary.json`), covering
all three queue-v195 families (12 cards): **14,617 passed / 0 failed / 1 ignored across 21
suites**; pushed to `origin/card-campaign`, remote SHA verified
`22b93628db08cdc9983caf82ae4ad3c53f270ded`.
