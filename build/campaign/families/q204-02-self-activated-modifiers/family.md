# q204-02-self-activated-modifiers (5 cards)

Queue-v204 family 2 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face creatures verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v204/families/q204-02-self-activated-modifiers/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v204/revalidation.tsv` (5 PASS). All five cards have zero pinned rulings.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blighted Bat | 542887e9-1032-4396-9cbb-aa3c11ee43a0 | Flying / {1}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/blighted_bat.ron`; `authoring/review-maps/blighted_bat.json` |
| Shriekdiver | f51e1660-e1c8-4122-8c43-321c820a1fc1 | Flying / {1}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/shriekdiver.ron`; `authoring/review-maps/shriekdiver.json` |
| Serpentine Kavu | cf252d71-77e7-438f-b774-28e5ab2f09f6 | {R}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/serpentine_kavu.ron`; `authoring/review-maps/serpentine_kavu.json` |
| Skyship Stalker | bece52d6-fc25-486a-9811-cfc3aeca285b | Flying / {R}: This creature gets +1/+0 until end of turn. / {R}: This creature gains first strike until end of turn. / {R}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/skyship_stalker.ron`; `authoring/review-maps/skyship_stalker.json` |
| Savage Knuckleblade | 5a4fabfe-a641-49b7-8134-9d9edeb8bf1b | {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn. / {2}{U}: Return this creature to its owner's hand. / {R}: This creature gains haste until end of turn. | `tricerules/tricerules-cards/data/savage_knuckleblade.ron`; `authoring/review-maps/savage_knuckleblade.json` |

## Typed semantics and shipped analogues

All five use existing typed primitives on `EffectSubject::Source`/`subject: Source`:

- **Blighted Bat** `{2}{B}` 2/1 Zombie Bat and **Shriekdiver** `{2}{B}` 2/1 Zombie Bird Warrior:
  printed `Flying`; one `{1}` activated ability with
  `GrantKeywords(subject: Source, keywords: [Haste])`.
- **Serpentine Kavu** `{4}{G}` 4/4 Kavu: one `{R}` activated ability with
  `GrantKeywords(subject: Source, keywords: [Haste])`; color identity is G/R from the printed
  `{R}` activation cost (CR 903.4).
- **Skyship Stalker** `{2}{R}{R}` 3/3 Cat Dragon: printed `Flying`; three independent `{R}`
  abilities: `PumpTarget(power: 1, toughness: 0, subject: Source)`,
  `GrantKeywords(subject: Source, keywords: [FirstStrike])`, and
  `GrantKeywords(subject: Source, keywords: [Haste])`.
- **Savage Knuckleblade** `{G}{U}{R}` 4/4 Ogre Warrior: `{2}{G}`
  `PumpTarget(power: 2, toughness: 2, subject: Source)` with
  `activation_limit: Some(PerTurn(max_activations: 1))`; `{2}{U}`
  `ReturnToOwnersHand(subject: Source)`; `{R}` `GrantKeywords(subject: Source,
  keywords: [Haste])`.

Copy-from: Disciple of the Old Ways / Goblin Rimerunner (`GrantKeywords(Source)`),
Immolating Souleater (`PumpTarget(Source)`), Azimaet Drake (`PerTurn(max_activations: 1)`),
Agoraphobia (`ReturnToOwnersHand(subject: Source)`), with printed Flying/keyword bodies.
CR 702.9a-b (flying), 602.1/602.2 (activated ability and costs), 602.5b (once-each-turn limit
resets with the turn), 611.2a/613.4c (until-end-of-turn pump/keyword grants), 400.7/608.2b
(source-bound return to owner's hand), 514.2 (cleanup expiry) and 903.4 (Serpentine Kavu color
identity). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

All five cards have zero pinned card-specific rulings. No ruling changed the printed behavior.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q204_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q204_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q204_canary_self_activated_simplest_serpentine_kavu_grants_haste_for_red`: exact `{4}{G}`
  cast, printed 4/4, `{R}` spends exact mana, grants haste only to the source, does not tap,
  and expires at cleanup.
- `q204_canary_self_activated_hardest_savage_knuckleblade_limits_pump_bounces_and_haste`: exact
  `{G}{U}{R}` cast, 4/4 body, first `{2}{G}` pump gives +2/+2, second pump is rejected without
  paying, `{R}` grants haste with the exact red mana pool asserted spent, and `{2}{U}` returns the
  source to its owner's hand with the exact `{2}{U}` pool asserted spent.
- `q204_self_activated_modifiers_reject_foreign_controller_activations_atomically`: all five
  cards and all nine activated abilities reject a noncontroller P1 activation after P0 passes
  priority with P1 holding the exact printed mana; P1's pool, P0's pool, source untapped state,
  controller, zone, printed power/toughness, absence of granted haste/first strike, and empty
  stack are asserted unchanged (no pump or bounce).
- `q204_self_activated_cards_cast_costs_bodies_and_underfunded_rejections`: exact cast cost,
  printed body/keywords and underfunded cast rejection for all five.
- `q204_blighted_bat_and_shriekdiver_grant_haste_exactly_and_reject_underfunded`: both 2/1
  fliers, underfunded `{1}` rejection with no mana spent, exact `{1}` haste grant only to self,
  no tap cost, cleanup expiry.
- `q204_serpentine_kavu_red_mana_requirement_haste_and_expiry`: green mana cannot pay `{R}`;
  exact red mana pays and grants haste only to self until cleanup.
- `q204_skyship_stalker_three_red_abilities_and_expiry`: underfunded rejections for all three
  abilities; repeated `{R}` pumps stack +1/+0 to 5/3, `{R}` grants first strike and haste;
  source-only effects and cleanup expiry back to 3/3 with only printed Flying.
- `q204_savage_knuckleblade_once_per_turn_reset_and_owner_hand_bounce`: underfunded rejections
  for all three abilities; once-per-turn pump rejects a second activation, resets on a later own
  turn, and self-bounce sends the card to its owner's hand even under opponent control (P1 pays
  the exact `{2}{U}` with its pool asserted empty and P0, the owner, receives the card); exact
  costs checked.
- Registry tests `q204_batch_identity_matches_the_pinned_bulk`,
  `q204_cards_fingerprint_match_pinned_oracle_text` and
  `q204_self_activated_modifiers_match_printed_shapes` assert identity, costs, bodies,
  keywords, color identity (including Serpentine Kavu's R identity), every activated cost and
  effect, and Savage Knuckleblade's `ActivationLimit::PerTurn { max_activations: 1 }`.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking,
privacy or physical-identity path).

## MTG applicability

All five cards are Commander-legal. CR 702.9a-b (flying), 602.1/602.2 (activated abilities and
costs), 602.5b (once-per-turn activation restriction), 611.2a/613.4c (until-end-of-turn pump and
keyword grants), 400.7/608.2b (source-bound self return to owner's hand), 514.2 (cleanup expiry)
and 903.4 (Serpentine Kavu's color identity includes its red activation cost).

## Evidence

- Red canary `build/campaign/queue-v204/evidence/20261221-101528-q204-red-canaries.log`
  (exit 101; all six batch canaries failed before RON admission).
- Green canary `build/campaign/queue-v204/evidence/20261221-102610-q204-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v204/evidence/20261221-114700-q204-scenario-tests.log`
  (exit 0, 26/26) and focused registry
  `build/campaign/queue-v204/evidence/20261221-120855-q204-registry-tests.log` (exit 0, 5/5).
- Final preparation `build/campaign/queue-v204/evidence/20261221-115407-q204-prepare.log`
  (exit 0: formatting, canonical IDs, conformance, 31 exact focused tests, authoring lint,
  4976 direct-RON maps with executable references, idempotent Refresh and checklist validation;
  logs under `build/verification-logs/prepare-card-batch-0ae09284-3039-4f3e-addd-0c59fa64d25a/`).
- Metadata Refresh added 13 fingerprint rows and 13 checklist flips (7346 -> 7359), no unrelated
  drift.

## Review

- Round 1 frozen bundle SHA-256
  `c499bc279628efe04a57d9e6b1de9c63f9e4c9a20bb6f948d9e82e76ce9aaab5`: **changes required
  (evidence-only)**. Definitions/maps/identities/shapes were correct, but no noncontroller/
  player-scope activation rejection was exercised for any of the five cards/nine abilities, and
  Savage Knuckleblade's runtime `{R}` and `{2}{U}` pools were not independently asserted. Fixed
  by adding `q204_self_activated_modifiers_reject_foreign_controller_activations_atomically`,
  explicit pool-zero assertions for the haste and self-bounce payments, map fixture references,
  family-record updates and refreshed evidence; no RON, map span/typed path, registry test or
  metadata semantics changed.
- Round 2 delta bundle SHA-256
  `2b77469c9f986bc876384d944b61aa610ec26f31439f63a9d33b84c854b3f64d`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking wording
  nits fixed without another review: the family record now says "exact `{2}{U}` pool" rather than
  "hybrid-cast pool", and the foreign-controller test's unchanged-characteristics wording is
  narrowed to the asserted power/toughness and absence of granted haste/first strike.

## Batch gate and delivery

Full batch gate on committed final tree `3742e09a2b61e2eb0612a0c9293ea8f3af722852` (product
commits `c80be1a33` + `3742e09a2`) via `build/campaign/run-final-gate.sh`: passing gate
`verify-af2c2dba-8bf6-486d-8c48-d4835263bed2` PASS exit 0
(`build/campaign/queue-v204/evidence/20261221-124223-q204-gate-batch-v204.log`, summary
`build/verification-logs/verify-af2c2dba-8bf6-486d-8c48-d4835263bed2/summary.json`): Git diff
check, Card Data Check and dependency boundary, every package format check, all-target Clippy
and the full Rust suite passed: **14,846 passed / 0 failed / 1 ignored across 21 suites**. The
full batch gate covers `q204-01-aura-return-restrictions`, `q204-02-self-activated-modifiers` and
`q204-03-activated-surveil-permanents` (13 cards). Product commits were pushed to
`origin/card-campaign`; `git ls-remote` verified remote SHA
`3742e09a2b61e2eb0612a0c9293ea8f3af722852`. Manual/GUI acceptance: **N/A**.
