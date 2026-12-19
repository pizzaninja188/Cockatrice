# q195-02-mana-utility-artifacts (4 cards)

Queue-v195 family 2 (multi-clause composition, 4 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v195/families/q195-02-mana-utility-artifacts/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl`. Revalidation record:
`build/campaign/queue-v195/revalidation.tsv` (4 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Commander's Sphere | 0b67c4e2-f88b-4e01-85a1-9d5f5b8db13b | {T}: Add one mana of any color in your commander's color identity. / Sacrifice this artifact: Draw a card. | `tricerules/tricerules-cards/data/commanders_sphere.ron`; `authoring/review-maps/commanders_sphere.json` |
| Murmuring Volume | 4baa7847-dfcc-4aa3-aa64-2deeaa3f013b | {T}: Add one mana of any color. / {2}, {T}, Discard a card: Draw a card. | `.../data/murmuring_volume.ron`; `.../review-maps/murmuring_volume.json` |
| Snapping Voidcraw | e495033b-f727-41e3-b7fc-7f5fa8abdd87 | Devoid / {T}: Add {C}{C}. / {3}{C}, {T}: Draw a card. | `.../data/snapping_voidcraw.ron`; `.../review-maps/snapping_voidcraw.json` |
| Savvy Profiteer | e96a9f9a-9326-4f0b-98ad-23210c97299f | {T}: Add {R}. / {3}, {T}: Create a Treasure token. | `.../data/savvy_profiteer.ron`; `.../review-maps/savvy_profiteer.json` |

## Typed semantics and shipped analogues

- Commander's Sphere maps `ProduceMana(options: [], commander_color_identity: true)` (Arcane
  Signet/Command Tower shape) and `SacrificeSelf` -> `Draw(count: 1)` (shipped sacrifice-self
  draw shape). Exact cost `{3}`, Artifact. CR 605.1a/605.3b, 903.4, 118.3/701.21a, 121.1.
- Murmuring Volume maps `{T}` -> `ProduceMana` with all five one-color options (Alloy Myr) and
  `{2}`, Tap, `Discard` -> `Draw(count: 1)` (Trading Post's discard-cost shape). CR 605.1a/
  605.3b, 602.1/602.2, 118.3/701.26, 701.8, 121.1.
- Snapping Voidcraw maps `CharacteristicDefiningAbility::Devoid` (Stalking Drone/Slaughter
  Drone), `{T}` -> two colorless `ProduceMana` (Sol Ring) and `{3}{C}`, Tap -> draw one
  (Prophet of Distortion). CR 702.114a, 903.4, 107.4j, 605.1a/605.3b, 602.1/602.2, 118.3, 701.26,
  121.1.
- Savvy Profiteer maps `{T}` -> red mana (shipped one-color tap mana) and `{3}`, Tap ->
  `CreateTokens(token: "treasure", count: 1)` (Fountainport shape), with a 2/1 Ferengi Rogue
  body. CR 605.1a/605.3b, 302.6/602.5a, 602.1/602.2, 118.3/701.26, 111.1/111.10a/111.4, 106.1a.
- Pinned ruling dispositions:
  - Commander's Sphere 2020-11-10 (three rulings): a commander with no colors in its color
    identity produces no mana and not `{C}`; two commanders combine their color identities;
    no commander produces no mana. All three are exercised by
    `q195_commanders_sphere_commander_identity_rulings_and_activation_paths` (empty and
    `eldrazi_devastator` identities produce nothing; Atraxa WUBG offers W/U/B/G; Atraxa +
    Daretti offer all five colors and reject a sixth option).
  - Snapping Voidcraw 2024-06-07 (five rulings): other effects may give a devoid card a color;
    removing Devoid still leaves it colorless; Devoid works in all zones; Devoid does not change
    Commander color identity; a devoid card is colorless, not colorless plus its mana-cost
    colors. The card's Devoid CDA is exercised in hand, stack, battlefield and graveyard with
    empty colors in every zone; registry identity asserts empty colors and green-blue color
    identity; color-setting/removal behavior is the existing shared Devoid CDA layer contract
    covered by `tricerules-core/src/engine/characteristics.rs` unit tests
    `color_defining_cda_sets_base_color_before_layer_five_effects` and
    `devoid_remains_applied_after_layer_six_ability_removal`, plus all-zone colorless/identity
    assertions in `q102`/`q189`/`q183`, and introduces no card-specific branch.
  - No other pinned rulings.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q195_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `q195_canary_artifacts_simplest_murmuring_volume`: casts Murmuring Volume as Artifact — Book,
  taps for one white mana, then pays exact `{2}`, tap and discard to draw one card.
- `q195_canary_artifacts_hardest_commanders_sphere`: casts/plays Sphere under a WUBG commander,
  chooses black from the four legal identity options, and sacrifices itself to draw a card.
- `q195_artifact_cards_cast_with_exact_characteristics_and_identity`: exact types, bodies,
  colors and mana values for all four cards (including colorless Devoid Snapping Voidcraw).
- `q195_murmuring_volume_offers_each_color_and_rejects_invalid_costs`: all five color options,
  extra-option rejection, exact-cost/discard/draw ordering, controller-only draw with opponent
  hand/library scope checks, source-left resolution, and empty-hand/underfunded/tapped/foreign
  rejections with exact foreign mana.
- `q195_commanders_sphere_commander_identity_rulings_and_activation_paths`: all three pinned
  rulings, each legal identity option, forged option rejection for both WUBG and two-commander
  identities, sacrifice draw with tapped source allowed, underfunded cast and foreign activation
  rejection.
- `q195_snapping_voidcraw_is_colorless_in_all_zones_and_requires_colorless_mana`: colorless in
  hand/stack/battlefield/graveyard, summoning sickness, `{C}{C}` output, exact `{3}{C}` draw,
  colored-only/underfunded/tapped/foreign rejections (with exact foreign `{3}{C}` mana and a
  foreign ability-0 attempt), and resolution after source leaves.
- `q195_savvy_profiteer_respects_summoning_sickness_and_creates_one_treasure`: both `{T}`
  abilities reject while sick, exact red mana and exact `{3}` plus tap Treasure creation for the
  controller, underfunded/tapped/foreign rejections (with exact foreign `{3}` mana), and
  resolution after source leaves.

Registry module `tricerules/tricerules-cards/tests/q195_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q195_batch_identity_matches_the_pinned_bulk`,
`q195_artifact_shapes`, `q195_cards_fingerprint_match_pinned_oracle_text`.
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

All pinned rulings are dispositioned above. Rules surface reuses existing shared engine/mana-
ability/cost/discard/draw/token/Devoid color-identity behavior; no new interactive, networking,
privacy or physical-identity path was added. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`cab24d6233b50c8eba0287d116e6f68e491ddaacedf5c2ad84fbd8a8840e9c66`: **changes required** —
definitions, maps, metadata and typed shapes were clean; missing evidence for Snapping
Voidcraw/Murmuring Volume/Savvy Profiteer foreign-controller activation with exact foreign
mana, Murmuring Volume source-left resolution and opponent player scope, plus two family-record
citation corrections (Devoid layer tests) and the two-commander extra-option assertion.
Fixes added exact foreign cost funding and ability-0 attempts, Murmuring Volume source-left and
opponent hand/library checks, the two-commander option-5 rejection, corrected Devoid layer-test
citations and map wording, and reran focused/preparation checks green.
Round 2 delta reviewer bundle SHA-256
`99c7393b5fdd9d0c63e7f89ecd8af16e8c994a2432785e5443d02c2234b646e8`: **approved for reviewed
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
