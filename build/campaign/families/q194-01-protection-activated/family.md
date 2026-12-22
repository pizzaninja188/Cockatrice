# q194-01-protection-activated (4 cards)

Queue-v194 family 1 (multi-clause composition, 4 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v194/families/q194-01-protection-activated/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl` (all empty: no pinned card rulings).
Revalidation record: `build/campaign/queue-v194/revalidation.tsv` (4 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Apostle of Purifying Light | 0b49dbdc-4f1d-4895-b263-a48c7b7e6b44 | Protection from black / {2}: Exile target card from a graveyard. | `tricerules/tricerules-cards/data/apostle_of_purifying_light.ron`; `authoring/review-maps/apostle_of_purifying_light.json` |
| Stromgald Crusader | 059ed13a-857c-420a-a127-5f720010b9fd | Protection from white / {B}: This creature gains flying until end of turn. / {B}{B}: This creature gets +1/+0 until end of turn. | `.../data/stromgald_crusader.ron`; `.../review-maps/stromgald_crusader.json` |
| White Shield Crusader | 96ef0bd9-4abb-49af-8744-0b2ad595a393 | Protection from black / {W}: This creature gains flying until end of turn. / {W}{W}: This creature gets +1/+0 until end of turn. | `.../data/white_shield_crusader.ron`; `.../review-maps/white_shield_crusader.json` |
| Withered Wretch | 29e13ec1-a239-4217-a2bd-24ff90745ec0 | {1}: Exile target card from a graveyard. | `.../data/withered_wretch.ron`; `.../review-maps/withered_wretch.json` |

## Typed semantics and shipped analogues

- Apostle of Purifying Light maps `protections: [Color(Black)]` (Duskrider Falcon / Paladin en-Vec
  color protection), a 2/1 white Human Cleric, and `{2}` activated
  `MoveGraveyardCards(filter: (owner: AnyPlayer), destination: Exile)` with one graveyard-card
  target group (`min: 1, max: 1`, "Choose target card in a graveyard"). Shipped analogue: Fade
  from Memory's target-graveyard-card exile; Heap Doll for the activation shape. CR 702.16a-f,
  602.1/602.2, 115.1/601.2c, 406.2/701.7b, 608.2b, 118.3.
- Withered Wretch is the same typed graveyard-target exile at `{1}` on a 2/2 black Zombie Cleric
  with no protection. CR 602.1/602.2, 115.1/601.2c, 406.2/701.7b, 608.2b, 118.3.
- Stromgald Crusader maps `protections: [Color(White)]`, `{B}` `GrantKeywords(subject: Source,
  keywords: [Flying])` (Whiptongue Frog) and `{B}{B}` `PumpTarget(power: 1, toughness: 0,
  subject: Source)` (Angelfire Crusader / Pyre Charger). CR 702.16a-f, 602.1/602.2, 118.3,
  702.9a-b, 611.2a/613 layer 6/514.2, 611.2c/613.4c/514.2.
- White Shield Crusader is the white-cost analogue with `protections: [Color(Black)]`, `{W}`
  flying grant and `{W}{W}` +1/+0 pump. CR 702.16a-f, 602.1/602.2, 118.3, 702.9a-b, 611.2a/
  613 layer 6/514.2, 611.2c/613.4c/514.2.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q194_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `scenario q194_batch_a::q194_canary_protection_simplest_withered_wretch`: casts Withered Wretch
  for `{1}{B}`, checks exact 2/2 Zombie Cleric identity and no protection, then pays `{1}` to
  exile a chosen opponent graveyard card while a bystander stays in the graveyard.
- `scenario q194_batch_a::q194_canary_protection_hardest_apostle_of_purifying_light`: casts
  Apostle for `{1}{W}`, verifies a 2/1 white Human Cleric with protection from black, rejects a
  black `murder` targeting it (preserving hand, mana and stack), then pays `{2}` to exile a
  graveyard card.
- `scenario q194_batch_a::q194_protection_cards_cast_with_exact_characteristics_and_protection_quality`:
  all four cards cast for their exact printed costs as the printed color/type/body with the
  correct protection quality (and none for Withered Wretch), no keywords.
- `scenario q194_batch_a::q194_protection_cards_protect_from_black_and_white_sources`: black
  removal rejects targeting either black-protected creature, white removal rejects targeting
  Stromgald Crusader, black blockers are rejected for both black-protected creatures, a white
  blocker is rejected for Stromgald, and combat damage from the protected color is prevented
  while the protected creature still deals its 2 damage.
- `scenario q194_batch_a::q194_protection_cards_exile_graveyard_cards_with_exact_costs_scope_and_stale_targets`:
  both graveyard activations target cards in either player's graveyard, exile only the chosen
  card, leave the source and bystanders intact, and reject underfunded, missing-target,
  battlefield-permanent-target, and foreign-player activations; a target that leaves the
  graveyard before resolution is not returned or moved again.
- `scenario q194_batch_a::q194_protection_cards_grant_flying_pump_expire_and_reject_underfunded_foreign`:
  each Crusader pays its exact flying and pump costs, gains the keyword / receives the +1/+0
  until cleanup expiry, and rejects underfunded and foreign activations atomically.
- `scenario q194_batch_a::q194_all_cards_reject_underfunded_casts_atomically`: all four cards
  reject an underfunded cast with mana, hand, zones, life and stack preserved.

Registry module `tricerules/tricerules-cards/tests/q194_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q194_batch_identity_matches_the_pinned_bulk`,
`q194_protection_activated_shapes`, `q194_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence (post-review fixes): red canary
`build/campaign/queue-v194/evidence/20261218-164007-677-q194-red-canary-scenario.log`
(exit 101, missing card data before admission); green canary
`20261218-165019-265-q194-green-canary-scenario.log` (exit 0; post-fix green canary
`20261218-175957-670-q194-green-canary-scenario-post-review-fix.log` exit 0); post-fix full scenario
`20261218-174733-619-q194-scenario-tests-post-review-fix.log` (exit 0); post-fix registry
`20261218-175432-814-q194-registry-tests-post-review-fix.log` (exit 0); post-fix preparation
(format, canonical IDs, conformance, all 25 exact focused tests, authoring lint, 14 review-map
executable references, metadata refresh) `evidence-preparation-post-review-fix.log` (exit 0).
Pre-fix logs are retained (`20261218-170515-837-q194-scenario-tests-round3.log`,
`20261218-171003-508-q194-registry-tests-round2.log`, `evidence-preparation-round3.log`).
Tests: 20 scenario + 5 registry = 25 focused tests across the three-family batch. `git diff
--check` passed.

## Rulings / acceptance

No pinned card rulings exist for these four Oracle IDs. All rules surface is existing shared
engine/targeting/cost/protection/combat/graveyard-exile behavior; no new interactive, networking,
privacy or physical-identity path was added. Manual/GUI acceptance: **N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`d526454aa9915b5940b7dfdf69c56ff93e6beac896de735dfb0534fc43b0b315`: **APPROVED for reviewed
semantics**, no blocking defects, no missing required evidence. Two non-blocking optional nits
were accepted/fixed in the frozen delta: (a) the foreign-activation path now snapshots
`before_pool` and asserts foreign mana and source-zone preservation instead of comparing a
recomputed pool tuple; (b) evidence citations now point at the post-review-fix scenario,
registry and preparation logs above. Definition, map and presentation semantics unchanged.
Round 2 delta bundle SHA-256
`1b4b6979607c800274430944f3bab9b18fcf93602a2e176d5b5e7297231aa5b2`: **APPROVED for reviewed
semantics (delta)**, no blocking defects or missing evidence. One non-blocking documentation nit
(layer-6 CR prose in this record) was accepted and corrected.

## Final gate and delivery

Combined full batch gate on unchanged committed tree
`57b5eaae3c8614558d2541151ea22fa17b23c44d` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-de1b508c-030a-43e2-b0ce-c4197389c510` PASS exit 0:
  `build/campaign/queue-v194/evidence/gate-batch-v194.log` / `.exit`, summary
  `build/verification-logs/verify-de1b508c-030a-43e2-b0ce-c4197389c510/summary.json`.
  Verification environment, Git diff check, Card Data Check and dependency boundary, every
  package format check, all-target Clippy and full Rust suite passed: **14,589 passed / 0 failed
  / 1 ignored across 21 suites** (14,564 q193 baseline plus 25 new q194 tests: 20 scenario, 5
  registry). Batch covers q194-01-protection-activated, q194-02-self-modify-creatures and
  q194-03-mana-ability-compositions (14 cards). Pushed to `origin/card-campaign`; `git ls-remote`
  verified remote SHA `57b5eaae3c8614558d2541151ea22fa17b23c44d`.
