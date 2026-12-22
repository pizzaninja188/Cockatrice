# q204-03-activated-surveil-permanents (5 cards)

Queue-v204 family 3 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face permanents verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v204/families/q204-03-activated-surveil-permanents/source/<oracle_id>.json`
and `rulings/<oracle_id>.jsonl`; revalidation is
`build/campaign/queue-v204/revalidation.tsv` (5 PASS). Pinned ruling counts: House Guildmage 3;
Rummaging Wizard 0; Lunatic Pandora 0; D'Vana Tendi 0; Coastal Bulwark 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Rummaging Wizard | 99002f0c-762b-4714-afe3-5b011350aefd | {2}{U}: Surveil 1. | `tricerules/tricerules-cards/data/rummaging_wizard.ron`; `authoring/review-maps/rummaging_wizard.json` |
| House Guildmage | 257cc8e9-55b4-4510-9d1f-5df8c1ae2061 | {1}{U}, {T}: Target creature doesn't untap during its controller's next untap step. / {2}{B}, {T}: Surveil 2. | `tricerules/tricerules-cards/data/house_guildmage.ron`; `authoring/review-maps/house_guildmage.json` |
| Lunatic Pandora | 34c65c7f-33ab-4f91-84ce-d0c8f4fc5832 | {2}, {T}: Surveil 1. / {6}, {T}, Sacrifice Lunatic Pandora: Destroy target nonland permanent. | `tricerules/tricerules-cards/data/lunatic_pandora.ron`; `authoring/review-maps/lunatic_pandora.json` |
| D'Vana Tendi, Optimistic Ensign | 6bb42689-b169-43cb-b787-f0e348063cd6 | {T}: Untap another target permanent. / {3}: Surveil 1. | `tricerules/tricerules-cards/data/dvana_tendi,_optimistic_ensign.ron`; `authoring/review-maps/dvana_tendi,_optimistic_ensign.json` |
| Coastal Bulwark | 449ed4b4-9e1e-4181-9090-af91802eba49 | Defender / This creature gets +2/+0 as long as you control an Island. / {2}, {T}: Surveil 1. | `tricerules/tricerules-cards/data/coastal_bulwark.ron`; `authoring/review-maps/coastal_bulwark.json` |

## Typed semantics and shipped analogues

All surveil effects reuse `LibraryPartition(count: N, top_min: 0, top_max: None, kind: Surveil)`:

- **Rummaging Wizard** `{3}{U}` 2/2 Human Wizard: `{2}{U}` surveil 1 with no tap cost.
- **House Guildmage** `{U}{B}` 2/2 Human Wizard:
  * `{1}{U}, {T}` → `SkipNextUntap(target: (kind: Creature))` with one 1..1 `Chosen` target group
    (prompt "Choose target creature"); copied from Chilling Grasp/Frost Lynx.
  * `{2}{B}, {T}` → surveil 2; copied from Curate's count.
- **Lunatic Pandora** `{1}` Legendary Artifact:
  * `{2}, {T}` → surveil 1.
  * `{6}, {T}, SacrificeSelf` → `Destroy(subject: Chosen((kind: AnyPermanent,
    excluded_permanent_types: [Land])))` with one 1..1 target group (prompt "Choose target
    nonland permanent"); copied from Atomize and Sinister Starfish.
- **D'Vana Tendi, Optimistic Ensign** `{1}{G/U}{G/U}` Legendary Creature — Orion Scientist 2/4:
  * `{T}` → `Untap(subject: Chosen((kind: AnyPermanent, excluded_objects: [Source])))` with one
    1..1 target group (prompt "Choose another target permanent"); copied from Forensic
    Researcher/Blossom Dryad.
  * `{3}` → surveil 1; no tap cost, so it works while tapped.
- **Coastal Bulwark** `{2}` Artifact Creature — Wall 1/3 with printed `Defender`:
  * `static_01` `ConditionalSelfModifier` with `Quantity(count: BattlefieldPermanents(filter:
    (controllers: Controller, matching: (kind: AnyPermanent, permanent_types: [Land],
    required_subtypes: ["Island"]))), min: Some(1))`, `delta_power: 2`, `delta_toughness: 0`;
    copied from Crimson Muckwader's land-subtype condition.
  * `{2}, {T}` → surveil 1.

CR 701.25 (surveil), 602.1/602.2 (activated abilities and costs), 115.1 (targets), 701.26
(tap/untap), 502.3/611.2a (skip next untap step), 701.8 (destroy), 118.3/701.21a (sacrifice as a
cost), 107.4e (hybrid mana), 702.3 (defender), 611.3/613.4c (conditional layer-7c modifier) and
608.2b (stale-target fizzle). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **House Guildmage (3)**:
  1. 2018-10-05 — the first ability doesn't tap the creature; it can target any creature,
     tapped or untapped; if the creature is already untapped at the beginning of its controller's
     next untap step, the effect won't do anything. Exercised by
     `q204_canary_surveil_hardest_house_guildmage_skips_untap_and_surveils_two` (target already
     tapped; ability leaves it tapped and the next untap step is skipped) and
     `q204_house_guildmage_skip_untap_untapped_stale_and_target_rejections` (untapped target is
     not tapped, skip marker created and consumed, stale target fizzles, noncreature target
     rejected without paying).
  2. 2024-01-12 — perform actions stated on a card in sequence; for some spells/abilities you
     surveil last. This card's second ability contains only surveil 2, so there is no other
     action to order; the test asserts resolution performs the surveil choice and changes no
     other zone/player state.
  3. 2024-01-12 — on surveil you may put all looked-at cards back on top, all into the
     graveyard, or some of each. Exercised by the keep-both + reorder and put-both branches in
     `q204_house_guildmage_surveil_two_keep_order_and_put_both`, and the split branch in
     `q204_canary_surveil_hardest_house_guildmage_skips_untap_and_surveils_two`.
- Rummaging Wizard, Lunatic Pandora, D'Vana Tendi and Coastal Bulwark have zero pinned rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q204_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q204_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q204_canary_surveil_simplest_rummaging_wizard_surveils_one_privately`: exact `{3}{U}` cast,
  2/2 body, exact `{2}{U}` activation with no tap, private surveil 1 look (candidate is only top
  card, no public reveal), top card to graveyard, second card becomes top, controller hand and
  opponent library unchanged.
- `q204_canary_surveil_hardest_house_guildmage_skips_untap_and_surveils_two`: exact `{U}{B}` cast;
  first ability exact `{1}{U}`+tap leaves tapped target tapped and applies the skip-next-untap
  label, consumed at the controller's next untap step; second ability exact `{2}{B}`+tap gives a
  private surveil 2 choice and moves one chosen card to the graveyard while keeping the other.
- `q204_surveil_cards_cast_costs_bodies_and_underfunded_rejections`: exact cast cost/body or
  artifact P/T and underfunded rejection for all five.
- `q204_dvana_tendi_hybrid_mana_cast_and_rejection`: `{1}{G/U}{G/U}` casts with either two green
  or two blue hybrid payments; colorless-only and one-green-one-generic casts are rejected with
  no mana spent.
- `q204_rummaging_wizard_keep_put_repeat_and_underfunded`: keep-top path, same-turn second
  activation with no tap, opponent library untouched, and blue-required underfunded rejection.
- `q204_house_guildmage_skip_untap_untapped_stale_and_target_rejections`: untapped legal target
  skip marker consumption, stale target fizzle, land target rejection without tap/mana.
- `q204_house_guildmage_surveil_two_keep_order_and_put_both`: keep both and choose a submitted
  order `[top[0], top[1]]` that changes the resulting top three from the initial
  `[top[0], top[1], top[2]]` to `[top[1], top[0], top[2]]` (proving the reorder branch is
  executed, not an identity order); put both into the graveyard.
- `q204_lunatic_pandora_surveil_destroy_nonland_rejections_and_self_target`: ability 0 exact
  `{2}`+tap surveil 1 private choice; ability 1 exact `{6}`+tap+sacrifice destroys an artifact and
  a creature, source is in graveyard as cost before resolution, bystander preserved; each
  sacrificed/destroyed card is asserted in its owner's graveyard and absent from the other
  player's graveyard; a P1-owned, P0-controlled artifact is destroyed into P1's owner graveyard
  while the P0-owned source is sacrificed into P0's; land target rejected without paying;
  targeting itself is legal at activation and the ability fizzles after the source is sacrificed.
- `q204_dvana_tendi_untap_permanent_surveil_and_rejections`: source-exclusion on ability 0,
  untap opponent's permanent only, untapped target no-op, land target legal, stale target
  fizzles, `{3}` surveil works while source is tapped and has no tap cost, underfunded rejection,
  source remains tapped after surveil.
- `q204_coastal_bulwark_defender_island_condition_and_surveil`: Defender prohibition; base 1/3
  with no Island, unchanged with opponent Island, +2/+0 to 3/3 with own Island, not stacking per
  Island, bonus removed when all Islands leave; exact `{2}`+tap surveil 1, private choice,
  tapped and underfunded rejections.
- `q204_targeted_activated_abilities_reject_empty_and_player_targets_atomically`: House Guildmage
  `activated_01`, Lunatic Pandora `activated_02`, and D'Vana Tendi `activated_01` reject both an
  empty target list and an explicit `TargetRefKind::Player` target with no mana spent, no tap or
  sacrifice, source still on the battlefield, and empty stack.
- `q204_activated_abilities_reject_underfunded_and_tapped_sources_atomically`: atomic
  rejections with no mana paid, no tap/sacrifice, source still untapped/on the battlefield where
  applicable, and empty stack for House Guildmage, Lunatic Pandora, D'Vana Tendi and Coastal
  Bulwark.
- Registry tests `q204_batch_identity_matches_the_pinned_bulk`,
  `q204_cards_fingerprint_match_pinned_oracle_text` and
  `q204_activated_surveil_permanents_match_printed_shapes` assert identity, costs, types,
  colors/color identity, hybrid cost, bodies, Defender, every activated cost/effect/target group
  and Coastal Bulwark's Island-conditional modifier.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no interactive, networking,
privacy or physical-identity path).

## MTG applicability

All five cards are Commander-legal. CR 701.25 (surveil), 602.1/602.2 (activated abilities and
costs), 115.1 (targets), 701.26 (tap/untap), 502.3/611.2a (skip next untap), 701.8 (destroy),
118.3/701.21a (sacrifice as cost), 107.4e (hybrid mana), 702.3 (defender), 611.3/613.4c
(conditional layer-7c modifier), 903.4 (color identity) and 608.2b (stale target fizzle).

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
  `508ff986aa0461f5b6db46114c9fbcd1a1fa1a9b228eda6ac37bd6f8e6ffceb2`: **changes required
  (evidence-only)**. Definitions/maps/identities/shapes were correct; gaps were missing empty/
  explicit-player target rejection for the three targeted abilities, missing owner-vs-controller
  graveyard destination/foreign-control destroy evidence for Lunatic Pandora, an ordering test
  that did not change initial top order, and incomplete atomic tap/stack rejection assertions.
  Fixed by adding `q204_targeted_activated_abilities_reject_empty_and_player_targets_atomically`
  with an explicit `TargetRefKind::Player` target, `assert_in_owner_graveyard` owner-destination
  assertions and a P1-owned/P0-controlled destroy case, the reordering assertion `[top[1],
  top[0], top[2]]`, complete tap/battlefield/stack rejection assertions, updated maps/family
  record/focused manifest and refreshed evidence; no RON, map span/typed path, registry test or
  metadata semantics changed.
- Round 2 delta bundle SHA-256
  `65c0c2cd1182d6d17b0be4798bc66eb1d199d614ba92e4e0a3406bd3ed1585ea`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking nits
  without another review: the transient failed scenario log `20261221-113909` remains in the
  preserved historical evidence (superseded by green `20261221-114700`), and the foreign-control
  Lunatic Pandora subcase repeats owner-graveyard assertions harmlessly.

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

The first gate attempt
`build/campaign/queue-v204/evidence/20261221-121356-q204-gate-batch-v204.log` exited 101 at the
existing shared test
`issue_454_activated_surveil::issue_454_excluded_two_mana_identities_stay_unregistered`, which
still asserted that Lunatic Pandora and Coastal Bulwark must stay unregistered. The exclusion
list was updated to leave only Laser Screwdriver in follow-up commit `3742e09a2` (focused
regression `build/campaign/queue-v204/evidence/20261221-123919-q204-issue454-surveil-regression.log`
exit 0, 6/6), and the full Rust+CardData gate was then rerun successfully. Because this shared
test changed, the full gate (not the routine narrow RON gate) was required for the family.
