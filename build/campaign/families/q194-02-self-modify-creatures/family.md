# q194-02-self-modify-creatures (5 cards)

Queue-v194 family 2 (multi-clause composition, 5 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v194/families/q194-02-self-modify-creatures/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl` (all empty: no pinned card rulings).
Revalidation record: `build/campaign/queue-v194/revalidation.tsv` (5 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Duergar Cave-Guard | 79d7950b-92c1-4431-a69e-26544eb0c7f0 | Wither / {R/W}: This creature gets +1/+0 until end of turn. | `tricerules/tricerules-cards/data/duergar_cave-guard.ron`; `authoring/review-maps/duergar_cave-guard.json` |
| Pavel Maliki | 41026872-3c7b-40c7-8d0b-9d2f9b6c3e91 | {B}{R}: Pavel Maliki gets +1/+0 until end of turn. | `.../data/pavel_maliki.ron`; `.../review-maps/pavel_maliki.json` |
| Rakshasa Deathdealer | acdc17cf-8f8c-42ee-bede-481ce00cf4bf | {B}{G}: This creature gets +2/+2 until end of turn. / {B}{G}: Regenerate this creature. | `.../data/rakshasa_deathdealer.ron`; `.../review-maps/rakshasa_deathdealer.json` |
| Trestle Troll | 8661d773-3b92-4fcf-8ffc-aced1ff7be8a | Defender / Reach / {1}{B}{G}: Regenerate this creature. | `.../data/trestle_troll.ron`; `.../review-maps/trestle_troll.json` |
| Truefire Paladin | 2a8a239c-7cc7-48d5-b34b-60b0da4e4b20 | Vigilance / {R}{W}: This creature gets +2/+0 until end of turn. / {R}{W}: This creature gains first strike until end of turn. | `.../data/truefire_paladin.ron`; `.../review-maps/truefire_paladin.json` |

## Typed semantics and shipped analogues

- Duergar Cave-Guard maps `keywords: [Wither]` (Sickle Ripper) and `{R/W}`
  `PumpTarget(power: 1, toughness: 0, subject: Source)` (Parapet Watchers hybrid activation; CR
  107.4e hybrid cost, 118.3, 611.2c/613.4c/514.2). CR 702.80a-b, 602.1/602.2.
- Pavel Maliki maps the Legendary supertype (Thriss-style `supertypes: ["Legendary"]`), 5/3
  Human body, and `{B}{R}` `PumpTarget(+1/+0, Source)` (Angelfire Crusader). CR 205.4a,
  602.1/602.2, 118.3, 611.2c/613.4c/514.2.
- Rakshasa Deathdealer maps two `{B}{G}` activations: `PumpTarget(+2/+2, Source)` and
  `Regenerate(subject: Source)` (Cudgel Troll / Skyshroud Troll). CR 602.1/602.2, 118.3,
  611.2c/613.4c/514.2, 701.19a-b.
- Trestle Troll maps `keywords: [Defender, Reach]` (Wall-style defensive keywords) and `{1}{B}{G}`
  `Regenerate(subject: Source)` (Skyshroud Troll), 1/4 Troll. CR 702.3, 702.17, 602.1/602.2,
  118.3, 701.19a-b.
- Truefire Paladin maps `keywords: [Vigilance]` (Alpine Watchdog), `{R}{W}`
  `PumpTarget(+2/+0, Source)` (Angelfire Crusader) and `{R}{W}`
  `GrantKeywords(subject: Source, keywords: [FirstStrike])` (Volcano Imp). CR 702.20a-b,
  602.1/602.2, 118.3, 611.2c/613.4c/514.2, 702.7, 611.2a/613.4c/514.2.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q194_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `scenario q194_batch_a::q194_canary_self_modify_simplest_pavel_maliki`: casts Pavel Maliki for
  `{4}{B}{R}` as a Legendary 5/3 Human, pays `{B}{R}` for +1/+0 until cleanup expiry.
- `scenario q194_batch_a::q194_canary_self_modify_hardest_rakhasa_deathdealer`: casts Rakshasa
  for `{B}{G}`, pays `{B}{G}` for +2/+2 and `{B}{G}` for a regeneration shield, survives lethal
  damage once (becoming tapped with cleared damage and consumed shield) and dies without a
  shield.
- `scenario q194_batch_a::q194_self_modify_cards_cast_with_exact_characteristics_and_keywords`:
  all five cards cast for exact costs as the printed types, supertypes, colors, body and printed
  keywords (Wither; Legendary; Demon; Defender+Reach; Vigilance).
- `scenario q194_batch_a::q194_self_modify_cards_pump_and_hybrid_activation_costs_and_expiry`:
  Duergar pays `{R/W}` with either half for +1/+0; Pavel pays `{B}{R}`; Rakshasa ability 0 pumps
  +2/+2 while ability 1 is regeneration; Truefire pays `{R}{W}` for +2/+0 and `{R}{W}` for first
  strike; every successful activation asserts its exact mana pool debit, and all pump/keyword
  effects (including Rakshasa +2/+2) expire at cleanup.
- `scenario q194_batch_a::q194_self_modify_cards_regenerate_wither_vigilance_and_combat_roles`:
  Rakshasa and Trestle Troll place and consume regeneration shields; Duergar's Wither places one
  -1/-1 counter instead of marked damage in combat; Trestle Troll cannot attack (Defender) and
  blocks a flyer (Reach); Truefire Paladin attacks untapped (Vigilance).
- `scenario q194_batch_a::q194_self_modify_cards_reject_underfunded_foreign_and_stale_source`:
  all seven unique activated abilities (the rejection table repeats Trestle Troll with a second
  generic-underpayment case) reject underfunded and foreign-player attempts atomically, with
  foreign pool, source tapped/zone state, regeneration shields, P/T and keyword state preserved;
  all seven abilities (Duergar/Pavel/Truefire pumps, Rakshasa/Trestle regeneration and Truefire
  first-strike grant) whose source leaves before resolution are parameterized to assert the
  source stays in the graveyard, no regeneration shield is added, no continuous effect is
  created, and the stack clears.
- `scenario q194_batch_a::q194_all_cards_reject_underfunded_casts_atomically`: all five cards
  reject underfunded casts with state preserved.

Registry module `tricerules/tricerules-cards/tests/q194_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q194_batch_identity_matches_the_pinned_bulk`,
`q194_self_modify_shapes`, `q194_cards_fingerprint_match_pinned_oracle_text`.

Focused evidence (post-review fixes): red canary
`build/campaign/queue-v194/evidence/20261218-164007-677-q194-red-canary-scenario.log`
(exit 101, missing card data before admission); green canary
`20261218-165019-265-q194-green-canary-scenario.log` (exit 0; post-fix green canary
`20261218-175957-670-q194-green-canary-scenario-post-review-fix.log` exit 0); post-fix full scenario
`20261218-174733-619-q194-scenario-tests-post-review-fix.log` (exit 0); post-fix registry
`20261218-175432-814-q194-registry-tests-post-review-fix.log` (exit 0); post-fix preparation
`evidence-preparation-post-review-fix.log` (exit 0). Pre-fix logs are retained. Total batch
focused tests: 20 scenario + 5 registry = 25. `git diff --check` passed.

## Rulings / acceptance

No pinned card rulings exist for these five Oracle IDs. All rules surface is existing shared
engine/activated-ability/hybrid-cost/pump/regeneration/wither/combat-keyword behavior; no new
interactive, networking, privacy or physical-identity path was added. Manual/GUI acceptance:
**N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`5366d154c0f58d35a8b5050c7a3288620e1830f7a404287cd4790c8d47d1a722`: **CHANGES REQUIRED** for
missing actual-card evidence (definitions/maps/identities/semantics clean). Fixes frozen for
round 2: (1) Rakshasa +2/+2 cleanup expiry is now asserted; (2) every successful pump/regenerate/
keyword-grant activation asserts its exact mana pool debit; (3) foreign-controller rejections
assert pool, source tapped/zone state, regeneration shields, P/T and keyword preservation; (4)
stale-source resolution now covers all five cards/all seven abilities with graveyard/stack/
no-shield/no-continuous-effect assertions and updated map fixture descriptions. Optional
comment-only CR layer citation corrected (613 layer 6) and family wording corrected. Round 2
delta bundle SHA-256 `f2a2471a51ede6576aa2f8dd959c0355a1731335cc2f3ecc30426491373eea59`:
**APPROVED for reviewed semantics (delta)**, no blocking defects, missing evidence or optional
nits remaining.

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
