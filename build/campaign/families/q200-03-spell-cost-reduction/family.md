# q200-03-spell-cost-reduction (5 cards)

Queue-v200 family 3 (simple single-primitive static cohort, 5 cards). All five are Commander-legal
normal single-face creatures whose only non-keyword printed clause is a controller-scoped
subtype-filtered generic spell-cost reduction, verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v200/families/q200-03-spell-cost-reduction/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v200/revalidation.tsv`
(5 PASS). Pinned ruling counts: Dragonspeaker Shaman 0, Stinkdrinker Daredevil 0, Kinjalli's
Caller 2, Knight of the Stampede 1, Starnheim Aspirant 3.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Dragonspeaker Shaman | 6a29f36b-7911-4d84-a3ae-546b131d5159 | Dragon spells you cast cost {2} less to cast. | `tricerules/tricerules-cards/data/dragonspeaker_shaman.ron`; `authoring/review-maps/dragonspeaker_shaman.json` |
| Stinkdrinker Daredevil | 25af5e13-ebe8-4bc4-b8fe-8b9aee59579c | Giant spells you cast cost {2} less to cast. | `.../data/stinkdrinker_daredevil.ron`; `.../review-maps/stinkdrinker_daredevil.json` |
| Kinjalli's Caller | bba6075b-8bbb-4496-80a9-bfa7f003d1e8 | Dinosaur spells you cast cost {1} less to cast. | `.../data/kinjallis_caller.ron`; `.../review-maps/kinjallis_caller.json` |
| Knight of the Stampede | 801d60c1-40b1-48b6-8800-afe1a21386f3 | Dinosaur spells you cast cost {2} less to cast. | `.../data/knight_of_the_stampede.ron`; `.../review-maps/knight_of_the_stampede.json` |
| Starnheim Aspirant | e7b92789-47a9-430a-ad57-be7b6c3d63cb | Angel spells you cast cost {2} less to cast. | `.../data/starnheim_aspirant.ron`; `.../review-maps/starnheim_aspirant.json` |

## Typed semantics and shipped analogues

All five use one `static_abilities` entry (`ability_id: "static_01"`, presentation
`OracleLines([1])`) with `StaticAbilityDef::SpellGenericReduction { casters: Controller,
spell_filter: Some(SpellCostFilter { required_subtypes: [printed subtype], ..default }), amount }`.
Each has no spell effect, targeting, activated abilities, triggered abilities or keywords. Copy of
Dragonlord's Servant / Ballyrush Banneret's required-subtype `SpellGenericReduction` and the
controller-scoped generic-only cost reduction path (CR 601.2f, 202.3, 205.3; correction to total
cost and unchanged mana value). Bodies and parameters:

- **Dragonspeaker Shaman**: Human Barbarian Shaman, `{1}{R}{R}`, 2/2; required subtype `Dragon`,
  amount `2`. Pinned rulings 0.
- **Stinkdrinker Daredevil**: Goblin Rogue, `{2}{R}`, 1/3; required subtype `Giant`, amount `2`.
  Pinned rulings 0.
- **Kinjalli's Caller**: Human Cleric, `{W}`, 0/3; required subtype `Dinosaur`, amount `1`. Pinned
  rulings 2.
- **Knight of the Stampede**: Human Knight, `{3}{G}`, 2/4; required subtype `Dinosaur`, amount
  `2`. Pinned ruling 1.
- **Starnheim Aspirant**: Human Cleric, `{2}{W}`, 2/2; required subtype `Angel`, amount `2`.
  Pinned rulings 3.

No new typed contract, primitive, keyword or presentation shape was added. Each map covers the
one printed line with `/faces/0/static_abilities/0/definition`; no tokens are referenced.
Manual/GUI acceptance is **N/A** (shared engine surfaces only).

## Pinned rulings disposition

- **Kinjalli's Caller (2, 2017-09-29 and 2018-01-19)**:
  1. "To determine the total cost of a Dinosaur spell, start with the mana cost or alternative
     cost you're paying, add any cost increases, then apply any cost reductions. The mana value of
     the creature remains unchanged, no matter what the total cost to cast it was." — **exercised**
     by the canary's exact reduced payment for `{4}{G}{G}` Colossal Dreadmaw at `{3}{G}{G}`, the
     underfunded `{2}{G}{G}` rejection, and the registry/scenario assertion that Colossal
     Dreadmaw's printed mana value stays 6.
  2. "If an effect refers to a '[subtype] spell' or '[subtype] card,' it refers only to a spell or
     card that has that subtype. For example, March of the Drowned is a card that benefits Pirates
     and features Pirates in its illustration, but it isn't a Pirate card." — **exercised** by the
     non-Dinosaur Grizzly Bears receiving zero reduction and the Dinosaur spells receiving the
     printed reduction.
- **Knight of the Stampede (1, 2018-01-19)**: the same subtype-only rule — **exercised** by the
  Dinosaur spell receiving its two-generic reduction and the non-Dinosaur creature spell receiving
  zero reduction; stacked with Kinjalli's Caller for three generic reduction.
- **Starnheim Aspirant (3, 2021-02-05)**:
  1. "To determine the total cost of a spell, start with the mana cost or alternative cost you're
     paying, add any cost increases, then apply any cost reductions (such as that of Starnheim
     Aspirant). The mana value of the spell is determined only by its mana cost, no matter what the
     total cost to cast the spell was." — **exercised** by the exact reduced `{1}{W}{W}` payment
     for `{3}{W}{W}` Serra Angel and the identity's printed-cost/mana-value assertions.
  2. "The cost reduction applies only to generic mana in the costs of Angel spells you cast. It
     can't reduce requirements of specific colors of mana." — **exercised** by the two-reduction
     assertions, the `{W}{W}` floor for Emancipation Angel, exact colored-pip payment for Serra
     Angel, and rejection of a generic-only `{3}` pool for Serra Angel with no mana spent.
  3. "An Angel spell is a creature spell with the creature type Angel. Instant, sorcery, and
     enchantment cards that may create Angel tokens are not Angel spells." — **exercised** by the
     noncreature Sorcery Angelic Edict receiving zero reduction and non-Angel Grizzly Bears
     receiving zero reduction, contrasted with the Angel creature spell receiving two.
- **Dragonspeaker Shaman (0)** and **Stinkdrinker Daredevil (0)**: no pinned rulings; subtype and
  controller scope are exercised by the dedicated actual-card scenario (Dragon and Giant spells
  reduced; cross-subtype and nonmatching spells zero; Adult Gold Dragon/Hill Giant cast at reduced
  cost with colored pips preserved).

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q200_batch_a.rs` (part of the 18-test
batch), registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q200_batch_a.rs`, registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q200_canary_cost_reduction_simplest_kinjallis_caller_reduces_dinosaurs_by_one`: exact `{W}`
  cost, 0/3 body, Dinosaur reduction 1, Grizzly Bears reduction 0, mana value preserved,
  underfunded `{2}{G}{G}` rejection atomically, exact `{3}{G}{G}` cast of 6/6 Colossal Dreadmaw.
- `q200_canary_cost_reduction_hardest_starnheim_aspirant_reduces_angel_generic_only_by_two`:
  exact `{2}{W}` cost, 2/2 body, Angel reduction 2, Angelic Edict/Grizzly Bears reduction 0,
  `{1}{W}{W}` Serra Angel and `{W}{W}` Emancipation Angel reduced casts, and rejection of
  generic-only payment for the printed white pips without spending mana.
- `q200_cost_reduction_dragonspeaker_shaman_and_stinkdrinker_daredevil_match_their_subtypes`:
  actual exact-cost 2/2 Shaman reducing only Adult Gold Dragon by 2 and casting it for `{1}{R}{W}`,
  non-Dragon Hill Giant/Grizzly Bears zero; actual exact-cost 1/3 Daredevil reducing only Hill
  Giant by 2 and casting it for `{1}{R}`, non-Giant Adult Gold Dragon/Grizzly Bears zero.
- `q200_cost_reduction_dinosaur_reducers_stack_and_preserve_colored_pips`: actual exact-cost 0/3
  Kinjalli's Caller and exact-cost 2/4 Knight of the Stampede stack to reduction 3 on Colossal
  Dreadmaw, non-Dinosaur zero, exact `{1}{G}{G}` reduced cast with colored `{G}{G}` preserved.
- `q200_cost_reduction_statics_apply_only_to_their_controller`: the opponent at their main phase
  gets reduction 0 on Colossal Dreadmaw and pays the full printed `{4}{G}{G}` cost (four
  generic plus two green), with their pool emptying exactly.
- Registry `q200_batch_identity_matches_the_pinned_bulk`,
  `q200_cards_fingerprint_match_pinned_oracle_text`, and
  `q200_spell_cost_reduction_statics_match_printed_shapes` assert exact identities, costs, types,
  bodies, controller scope, subtype filters and amounts.

## Evidence and delivery

- Red canary `build/campaign/queue-v200/evidence/20261219-093850-765-q200-red-canary.log`
  (wrapper exit 1; 6/6 canaries failed with MissingCard before RON admission).
- Green canary `build/campaign/queue-v200/evidence/20261219-095110-611-q200-green-canary.log`
  (exit 0, 6/6).
- Preparation batch `prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c` (exit 0:
  formatting, canonical IDs, conformance, 23 focused tests, authoring lint, 14 map checks,
  idempotent Refresh; summary `build/campaign/queue-v200/evidence/20261219-104346-738-q200-prepare-post-review-fix.log`).
- Metadata Refresh `card-data-4db5af0d-c9c0-443b-817f-a77016335f30` added 14
  fingerprint rows and 14 checklist flips; the preparation refresh
  `card-data-43a67d8e-3d66-464b-9cfd-529bdd6347b3` was idempotent; no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `357637519f77c1c556012bc74e22194df0c00b4d098ad1cda31cba88466130a5`: **approved for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit:
  removed the stray `702.9? none printed` comment fragment from `kinjallis_caller.ron`
  (comment-only; no semantics, map, fingerprint, checklist or test change; no second review
  requested per the evidence/wording-only rule); preparation then reran green
  (`prepare-card-batch-d77d4ad3-fc3a-4a33-aa9c-eaa0a941745c`, 23 focused exact tests, 14 maps,
  lint, refresh).
- Combined final batch gate on the unchanged committed product tree
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` via `build/campaign/run-final-gate.sh`:
  passing gate `verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714` PASS exit 0
  (`build/campaign/queue-v200/evidence/20261219-105804-176-gate-batch-v200.log`,
  summary `build/verification-logs/verify-70d7a5c7-c305-4a69-8de2-78e7f17a4714/summary.json`).
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,739 passed / 0 failed / 1 ignored
  across 21 suites**. The combined gate covers `q200-01-flashback-riders`,
  `q200-02-etb-destroy-cohort` and `q200-03-spell-cost-reduction` (14 cards). Product commit
  `1a951314bb1c9a5ffe3f16291ea2e8c01ab3078f` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
