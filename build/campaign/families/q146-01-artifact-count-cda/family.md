# q146-01-artifact-count-cda

Three artifacts whose shared typed shape is one `CharacteristicDefiningAbility::
CountScaledPowerToughness` whose count expression is the shipped
`BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: AnyPermanent,
permanent_types: [Artifact])))`: power equal to the number of artifacts you control. Mirkwood
Pathmaker and Lumbering Worldwagon ship the same CDA over lands; Utrom Monitor, Scholar of Stars
and Clock of Omens ship the same artifact battlefield count and filter in other typed positions.
The composition is existing typed support in one struct; no engine change.

## Cards

| Card | Oracle ID | Cost | Type line | P/T | Oracle text |
|---|---|---|---|---|---|
| Brotherhood Vertibird | `3b000071-3768-44cf-8957-180d0e94c988` | `{3}` | Artifact — Vehicle | \*/4 | Flying / power CDA / Crew 2 |
| Cephalopod Sentry | `e8270c29-1887-4d3f-b70f-6b79ada8fe47` | `{2}{W}{U}` | Artifact Creature — Phyrexian Squid | \*/5 | Flying / power CDA |
| Filigree Attendant | `ab7c9e72-8f30-47f7-918c-cd3c0593d704` | `{2}{U}{U}` | Artifact Creature — Homunculus | \*/3 | Flying / power CDA |

Exact source and rulings: `source/<oracle_id>.json` and `rulings/<oracle_id>.jsonl` under
`build/campaign/queue-v146/families/q146-01-artifact-count-cda/`, copied from the pinned bulk
SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings
SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Pinned 2024-03-08
(Vertibird), 2023-02-04 (Sentry) and 2021-06-18 (Attendant) rulings confirm the CDA works in all
zones; the Vertibird and Sentry rulings also confirm it counts itself while on the battlefield and
still an artifact.

## The stable typed shape

1. One `characteristic_defining_abilities[0].definition == CountScaledPowerToughness { count:
   CountExpression::Cohort { cohort: Battlefield(filter with permanent_types: [Artifact]),
   aggregate: Count }, power_per_match: 1, toughness_per_match: 0 }` (CR 604.3, 208.2a, 613.4a).
   The filter is `controllers: Controller`, no source exclusion and no characteristic predicate,
   so it counts every artifact its controller controls, including the source itself.
2. The printed `*` power is authored as an absent `power`; the printed toughness is literal.
3. Printed flying (CR 702.9). Brotherhood Vertibird's Crew 2 is the shipped aggregate tap payment
   plus `AddTypes(Source, Creature)` (CR 702.122), copied from Lumbering Worldwagon with minimum 2.

## Copy from / differences

| Card | Copy from | Differences |
|---|---|---|
| Filigree Attendant | Mirkwood Pathmaker CDA + printed flying | artifact count instead of land count; power only |
| Cephalopod Sentry | Filigree Attendant | body, mana cost, toughness 5 |
| Brotherhood Vertibird | Filigree Attendant + Lumbering Worldwagon Crew | artifact Vehicle, toughness 4, Crew 2 |

## Canaries and tests

- Simplest canary: **Filigree Attendant** — starts 1/3 counting itself; 3/3 with two other
  artifacts you control; ignores an opponent's artifact; shrinks as artifacts leave.
- Hardest canary: **Brotherhood Vertibird** — an uncrewed Vehicle is not a creature and has no
  power; one 1-power creature cannot pay Crew 2 and is not tapped; two 1-power creatures aggregate
  to pay Crew 2; the payer is tapped and the Vehicle is not; the crewed Vehicle is a 1/4, and two
  more artifacts make it 3/4 while toughness stays 4 and flying remains. The registry test pins
  the exact `TapPermanents(AggregateMinimum { 2, CurrentPower }, creature/you, exclude_source)`
  cost shape.
- Shared coverage: `q146_artifact_count_cards_share_the_printed_cda` (all three bodies, live
  counts, opponent exclusion, printed toughness and flying, and a CR 604.3 outside-the-battlefield
  power check; the shipped `issue_215_crew::worldwagon_cda_is_live_and_follows_layer_7_order`
  fixture additionally exercises the shared all-zone CDA primitive).
- Scenario: `tricerules-core/tests/scenario/q146_batch_a.rs`; registry:
  `tricerules-cards/tests/q146_batch_a.rs` (identity, fingerprints, CDA shape, Crew effect).
- Review maps: `tricerules/tricerules-cards/authoring/review-maps/<card>.json`.

## Evidence

- Intended red with the simplest canary absent: `MissingCard("filigree_attendant")`, exit 101 —
  `build/campaign/queue-v146/evidence/q146-canary-red.log`.
- Focused green after implementation: scenario **9/9**, registry **4/4**
  (`q146-scenario-green.log`, `q146-registry-green.log`).
- Preflight: formatting check, focused Clippy, direct-RON/map evidence, metadata Check and
  `git diff --check` all exit 0 (`q146-fmt.log`, `q146-clippy.log`, `q146-map-evidence.log`,
  `q146-metadata-check.log`, `q146-diff-check.log`). `revalidation.tsv`'s `impl_now=FAIL;
  map_now=FAIL` columns are pre-implementation selection facts; the PASS verdict is identity
  revalidation, not post-implementation registration.
- Metadata Refresh added exactly 9 fingerprint rows and 9 checklist flips for the batch; no
  unrelated drift (`build/verification-logs/card-data-c11d28ad-68d2-4d86-be7b-eef02afc9dc9/`).

## Review

Round 1 on frozen bundle `review-bundle-q146-01-artifact-count-cda`
(`7493454ddf70a80e514a32252dc607c30052981680caf91e32caa44d64f8a065`): **approved for reviewed
semantics, no blocking card defect**. The reviewer required the Crew cost and payment behavior to
be pinned (exact `TapPermanents(AggregateMinimum { 2, CurrentPower })`, payer taps, Vehicle does
not, 1-power payer rejected, two 1-power payers aggregate) and noted the pre-reformat formatting
log. Both were fixed; the optional analogue/revalidation wording was accepted. Round 2 delta review on the final bundle
(`{hash_}`) approved the evidence changes with no blocking defects; optional polish was deferred.

## Batch

Queue-v146 consolidated full gate `verify-865ba493-7516-4c33-864a-2e2bc3a6964c`, exit 0: **13,498 passed / 0 failed / 1 ignored across
21 suites**, covering the three artifact-count CDA cards of families 01 and 03. Family 02 was ejected for issue #555
before admission. The gate included CardData, the dependency boundary, every package format check,
all-target Clippy and the full Rust suite.

## Blockers and gaps

No blocked card and no partial admission. The artifact battlefield count, count-scaled CDA and
Crew 2 are shipped typed entries; the only changes are card data, review maps, dedicated tests,
their two module registrations and the expected generated metadata (nine fingerprint rows and
nine checklist flips).
