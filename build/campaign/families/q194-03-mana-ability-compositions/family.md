# q194-03-mana-ability-compositions (5 cards)

Queue-v194 family 3 (multi-clause composition, 5 cards). All cards are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source snapshots:
`build/campaign/queue-v194/families/q194-03-mana-ability-compositions/source/<oracle_id>.json`
and rulings snapshots under `.../rulings/<oracle_id>.jsonl` (Goldhound has 3 pinned 2022-04-29
rulings; all others empty). Revalidation record: `build/campaign/queue-v194/revalidation.tsv`
(5 PASS).

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Blood Celebrant | 695ce90b-a5a2-4d8c-ac05-07f04010603e | {B}, Pay 1 life: Add one mana of any color. | `tricerules/tricerules-cards/data/blood_celebrant.ron`; `authoring/review-maps/blood_celebrant.json` |
| Crystal Vein | 616d6013-24f4-4999-9bf3-5b0764e52fa6 | {T}: Add {C}. / {T}, Sacrifice this land: Add {C}{C}. | `.../data/crystal_vein.ron`; `.../review-maps/crystal_vein.json` |
| Fire Sprites | fc5e42b5-4da2-4777-828b-138c0a5d234f | Flying / {G}, {T}: Add {R}. | `.../data/fire_sprites.ron`; `.../review-maps/fire_sprites.json` |
| Goldhound | b5eb72bb-897f-4911-a797-3153c31df3e0 | First strike / Menace / {T}, Sacrifice this creature: Add one mana of any color. | `.../data/goldhound.ron`; `.../review-maps/goldhound.json` |
| Skyshroud Elf | 84a666a0-e453-4b34-815c-48dbfc9b4f4b | {T}: Add {G}. / {1}: Add {R} or {W}. | `.../data/skyshroud_elf.ron`; `.../review-maps/skyshroud_elf.json` |

## Typed semantics and shipped analogues

- Blood Celebrant maps `costs: [Mana("{B}"), PayLife(amount: 1)]` and
  `ProduceMana(options: [(w:1), (u:1), (b:1), (r:1), (g:1)])` (Sunbaked Canyon's tap+pay-life
  mana shape combined with Lifespring Druid's five-color options). CR 605.1a/605.3b, 602.2,
  118.3, 119.4, 106.1a.
- Crystal Vein maps two `ProduceMana` land abilities: `{T}` -> colorless 1 and `{T},
  SacrificeSelf` -> colorless 2 (Irrigation Ditch / Geothermal Crevice tap-sacrifice mana shape,
  Sol Ring/Palladium Myr colorless outputs). CR 305.6, 605.1a/605.3b, 118.3, 701.26, 701.21a.
- Fire Sprites maps `keywords: [Flying]` and `{G}, {T}` -> red 1 `ProduceMana` (Ceta Disciple's
  off-color mana ability plus Birds of Paradise's Flying). CR 702.9a-b, 605.1a/605.3b, 602.2,
  118.3, 107.4.
- Goldhound maps `types: ["Artifact", "Creature", "Treasure", "Dog"]`, `keywords:
  [FirstStrike, Menace]`, and `{T}, SacrificeSelf` -> five-color `ProduceMana` (Lifespring Druid
  options plus the tap-sacrifice cost). Pinned 2022-04-29 rulings disposition:
  1. Since Goldhound is a creature, its `{T}` ability cannot be activated while summoning sick
     unless it has haste — existing shared CR 302.6/602.5a tap-cost enforcement; tested by the
     canary and exact-cost scenario.
  2. An effect referring to a Treasure means any Treasure artifact, not just a Treasure token —
     Goldhound carries the printed `Treasure` subtype in its `types` list; tested by casting
     `gold_rush` with Goldhound on the battlefield and observing it count as a second Treasure.
  3. Treasure is an artifact type and Dog is a creature type, not the reverse — the flat
     printed subtype list keeps `Treasure` and `Dog` distinct with `Artifact` and `Creature`
     card types; registry and scenario identity tests assert the exact type list, `is_artifact`,
     `is_creature`, and artifact/creature destruction targeting.
  CR 702.7, 702.111a-c, 205.3, 605.1a/605.3b, 118.3, 701.26, 701.21a, 302.6, 602.5a.
- Skyshroud Elf maps `{T}` -> green 1 and the tap-free `{1}` -> red-or-white `ProduceMana`
  (Bog Initiate / Shire Scarecrow tap-free `{1}` mana ability with the two-option choice). CR
  605.1a/605.3b, 602.2, 118.3, 106.1.

No new typed contract, primitive, keyword or presentation shape was added.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q194_batch_a.rs`, harness registration
`tricerules/tricerules-core/tests/scenario.rs`:

- `scenario q194_batch_a::q194_canary_mana_simplest_fire_sprites`: casts Fire Sprites for
  `{1}{G}` as a 1/1 Flying Faerie, advances a turn, then pays `{G}, {T}` for exactly one red mana
  with immediate no-stack resolution.
- `scenario q194_batch_a::q194_canary_mana_hardest_goldhound`: casts Goldhound for `{R}` as a
  1/1 Artifact Creature — Treasure Dog with First strike and Menace, rejects its same-turn
  summoning-sick `{T}` activation, then next turn sacrifices it for green mana.
- `scenario q194_batch_a::q194_mana_cards_cast_or_play_with_exact_characteristics_and_identity`:
  all five cards are cast/played for exact printed characteristics plus registry color identity
  (including Crystal Vein entering as a colorless land and Goldhound's Treasure Dog type line).
- `scenario q194_batch_a::q194_mana_cards_produce_exact_mana_options_and_reject_extra_options`:
  Blood Celebrant and Goldhound offer each of the five colors (and reject option 5); Fire Sprites
  produces only red; Skyshroud Elf produces green or exactly red/white (rejecting a third option);
  Crystal Vein produces one or two colorless mana and sacrifices itself only for the second.
- `scenario q194_batch_a::q194_mana_cards_require_exact_costs_and_respect_summoning_sickness`:
  Fire Sprites and Goldhound respect summoning sickness on `{T}`; Fire Sprites also rejects a
  ready source missing green mana atomically and an already-tapped source with green mana
  available; Skyshroud Elf's `{T}` ability is blocked while summoning sick or already tapped,
  its `{1}` ability works while summoning sick and while tapped, and rejects zero mana
  atomically; Blood Celebrant requires `{B}` plus 1 life and rejects non-black mana while
  preserving mana and life.
- `scenario q194_batch_a::q194_mana_cards_reject_foreign_activation_and_unsupported_costs`:
  foreign players cannot activate any of the seven mana abilities, with concrete pre-attempt
  pool and both players' life snapshots proving preservation, source tapped/zone state and
  stack preserved; invalid option indexes are rejected atomically without life loss or
  sacrifice.
- `scenario q194_batch_a::q194_all_cards_reject_underfunded_casts_atomically`: all nonland cards
  (including these four) reject underfunded casts with state preserved.
- `scenario q194_batch_a::q194_goldhound_treasure_and_dog_subtypes_match_actual_card_predicates`:
  Goldhound counts as a Treasure artifact for Gold Rush (bear gets +4/+4 from Goldhound plus the
  created Treasure token) and is a legal target for both `shatter` (artifact) and `murder`
  (creature).

Registry module `tricerules/tricerules-cards/tests/q194_batch_a.rs` registered in
`tests/suites/mechanic_registry.rs`: `q194_batch_identity_matches_the_pinned_bulk`,
`q194_mana_ability_shapes`, `q194_cards_fingerprint_match_pinned_oracle_text`.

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

Goldhound's three pinned 2022-04-29 rulings are dispositioned above; all five cards' rules
surface is existing shared engine/cost/payment/mana-ability/summoning-sickness behavior; no new
interactive, networking, privacy or physical-identity path was added. Manual/GUI acceptance:
**N/A**.

## Review and delivery

Round 1 reviewer bundle SHA-256
`9bd6cadbe04e1e701b5f67e1766f4078664a1738d965ca02bf16a7e43f1763ad`: **CHANGES REQUIRED** —
definitions/maps/identities are clean, but one invalid test assertion and missing negative
activation evidence were blocking. Fixes frozen for round 2: (1) the foreign-activation test
snapshots `before_pool` and both players' life totals, then asserts preservation after every
rejected attempt instead of comparing a recomputed pool tuple; (2) Fire Sprites now provably
rejects a tapped ready source with green mana available and a ready source missing green mana;
(3) Skyshroud Elf now provably rejects its tap-free `{1}` ability with zero mana and its `{T}`
ability while already tapped; (4) Blood Celebrant now provably rejects non-black mana while
preserving mana and life. Map fixture descriptions updated to match the strengthened tests.
Round 2 delta bundle SHA-256
`242cd57e53e46e861a858fbd9bc08ec6785cd034b5616fb4808661ae0be7a1d8`: **APPROVED for reviewed
semantics (delta)**, no blocking defects, missing evidence or optional nits remaining.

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
