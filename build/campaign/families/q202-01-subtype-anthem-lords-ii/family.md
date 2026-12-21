# q202-01-subtype-anthem-lords-ii (6 cards)

Queue-v202 family 1 (simple single-primitive cohort, 6 cards). All six are Commander-legal normal
single-face creatures verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v202/families/q202-01-subtype-anthem-lords-ii/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v202/revalidation.tsv` (6 PASS).
Pinned ruling counts: Drogskol Captain 0; Knight Exemplar 4; Stromkirk Captain 1; Oathsworn Giant 0;
Battleground Geist 0; Chief of the Foundry 1.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Drogskol Captain | c33604ac-636a-43ad-9efe-8d7b3a28bf81 | Flying / Other Spirit creatures you control get +1/+1 and have hexproof. | `tricerules/tricerules-cards/data/drogskol_captain.ron`; `authoring/review-maps/drogskol_captain.json` |
| Knight Exemplar | ecb198fc-5663-4380-b2da-ad54421e966d | First strike / Other Knight creatures you control get +1/+1 and have indestructible. | `tricerules/tricerules-cards/data/knight_exemplar.ron`; `authoring/review-maps/knight_exemplar.json` |
| Stromkirk Captain | 599c3fd6-3309-4b5d-adec-9c4062848ad5 | First strike / Other Vampire creatures you control get +1/+1 and have first strike. | `tricerules/tricerules-cards/data/stromkirk_captain.ron`; `authoring/review-maps/stromkirk_captain.json` |
| Oathsworn Giant | d3828907-1321-40ca-9531-30401e82a6b8 | Vigilance / Other creatures you control get +0/+2 and have vigilance. | `tricerules/tricerules-cards/data/oathsworn_giant.ron`; `authoring/review-maps/oathsworn_giant.json` |
| Battleground Geist | 2450d35b-7d87-4885-b396-f8e1d3ac0b22 | Flying / Other Spirit creatures you control get +1/+0. | `tricerules/tricerules-cards/data/battleground_geist.ron`; `authoring/review-maps/battleground_geist.json` |
| Chief of the Foundry | 4fdfa41a-75a5-4b36-8c9e-083e26d137e2 | Other artifact creatures you control get +1/+1. | `tricerules/tricerules-cards/data/chief_of_the_foundry.ron`; `authoring/review-maps/chief_of_the_foundry.json` |

## Typed semantics and shipped analogues

- **Drogskol Captain** (`{1}{W}{U}`, 2/2 Spirit Soldier, printed Flying): `static_01` `AnthemPt`
  with filter `controller: YouControl`, `exclude_self: true`, matching `Creature` with
  `required_subtypes: ["Spirit"]`, `delta_power: 1`, `delta_toughness: 1`; `static_02`
  `AnthemKeyword` with the same filter and `keyword: Hexproof`; both presentation line 2.
- **Knight Exemplar** (`{1}{W}{W}`, 2/2 Human Knight, printed First strike): same pair for
  `Knight`, +1/+1, `Indestructible`.
- **Stromkirk Captain** (`{1}{B}{R}`, 2/2 Vampire Soldier, printed First strike): same pair for
  `Vampire`, +1/+1, `FirstStrike`.
- **Oathsworn Giant** (`{4}{W}{W}`, 3/4 Giant Soldier, printed Vigilance): same pair with no
  subtype filter (`controller: YouControl, exclude_self: true`), +0/+2, `Vigilance`.
- **Battleground Geist** (`{4}{U}`, 3/3 Spirit, printed Flying): single `AnthemPt` for `Spirit`,
  +1/+0.
- **Chief of the Foundry** (`{3}`, 2/3 Artifact Creature — Construct): single `AnthemPt` with
  filter matching `Creature` and `permanent_types: [Artifact]`, +1/+1.

Every definition reuses the reviewed subtype-anthem `AnthemPt` filter from Benalish Marshal /
Merfolk Mistbinder and, where printed, Captain of the Watch / Goblin Chieftain's combined
`AnthemPt` + `AnthemKeyword` pair. CR 604.2/611.3b (continuous static effect while the source
remains), 613.1f (layer 6 keyword grant), 613.4c (layer 7c P/T modification), 109.5 ("you"
resolves to the source's controller), printed "other" excludes only the source; CR 702.9a
(Flying), 702.7a-b (First strike), 702.20a-b (Vigilance), 702.18 (Hexproof) and 702.12a-b
(Indestructible). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **Knight Exemplar (4)**: (1) 2010-08-15 simultaneous destroy of Exemplar and another Knight
  destroys only the Exemplar — exercised by `Damnation` with Exemplar, another Knight and a
  non-Knight in `q202_knight_exemplar_rulings_and_chief_of_the_foundry_marked_damage`; (2)
  2013-07-01 indestructible stops lethal damage/deathtouch/destroy but not toughness 0 or
  sacrifice — destroy and toughness-0 (`Disfigure`) are exercised by Knight-specific assertions,
  while lethal-damage-on-indestructible and deathtouch are the shared indestructible keyword/SBA
  path already covered by existing regressions (the Knight canary also checks marked damage
  becoming lethal after Exemplar leaves); (3) 2013-07-01 two Exemplars grant each other +1/+1 and
  indestructible — exercised by two copies; (4) 2013-07-01 marked damage becomes lethal when
  Exemplar leaves — exercised in the canary (2 marked damage on a pumped 3/3 Knight, then Murder
  on Exemplar).
- **Stromkirk Captain (1)**: 2011-01-22 a creature that deals first-strike damage and then loses
  first strike does not deal regular combat damage — exercised by
  `q202_stromkirk_captain_first_strike_and_losing_it_after_first_strike_damage` (Vampire deals
  pumped 2 damage in the first-strike step; the Captain is removed from the battlefield by fixture
  state transition before the regular step because the engine does not currently admit instant
  casts in the `FirstStrikeDamage` priority step; the 2/3 blocker survives with 2 damage and the
  now 1/2 Vampire dies to the blocker).
- **Chief of the Foundry (1)**: 2020-08-07 marked damage on an artifact creature becomes lethal
  if the Chief leaves — exercised with Shock on a pumped 2/2 Myr (3/3 survives with 2 damage),
  then Murder on the Chief, destroying the 2/2 Myr by state-based actions.
- Drogskol Captain, Oathsworn Giant and Battleground Geist have zero pinned rulings.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q202_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module `tricerules/tricerules-cards/tests/q202_batch_a.rs`
(registered in `tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q202_canary_lords_simplest_battleground_geist_pumps_only_another_spirit`: exact `{4}{U}`
  cast, printed 3/3 body, Flying, +1/+0 to another controlled Spirit, self/non-Spirit/opponent
  exclusions.
- `q202_canary_lords_hardest_knight_exemplar_grants_indestructible_and_survives_destruction`:
  exact `{1}{W}{W}` cast, printed 2/2 First strike, self-exclusion, +1/+1 and indestructible on
  another Knight, Murder survival, and marked-damage lethality after Exemplar leaves.
- `q202_lords_each_card_pumps_only_matching_other_controlled_creatures`: table-driven execution
  of all six actual cards; exact payment, printed body/keywords, self-exclusion, matching
  controlled buddy bonus and granted keyword, nonmatching/opponent/noncreature artifact
  exclusions, including Oathsworn Giant's all-other-creatures scope and Chief of the Foundry's
  artifact-creature filter.
- `q202_lords_apply_dynamically_stack_and_stop_when_source_leaves`: all six affect later entries
  dynamically, stop when the source leaves, and two copies stack with each copy affecting only the
  other copy.
- `q202_lords_cast_costs_and_underfunded_rejections`: all six exact casts and underfunded cast
  rejections with no mana spent, nothing on the stack and the card retained in hand.
- `q202_lords_hexproof_prevents_opponent_targeting_and_allows_controller_targeting`: Drogskol
  Captain's granted hexproof rejects an opponent's Unsummon while allowing the controller's own
  Unsummon; the returned Spirit loses the anthem.
- `q202_knight_exemplar_rulings_and_chief_of_the_foundry_marked_damage`: Knight Exemplar's
  simultaneous destruction, toughness-0 and two-copy rulings plus Chief of the Foundry's marked
  damage ruling.
- `q202_stromkirk_captain_first_strike_and_losing_it_after_first_strike_damage`: actual first
  strike combat step and the pinned 2011-01-22 ruling.
- Registry `q202_batch_identity_matches_the_pinned_bulk`,
  `q202_cards_fingerprint_match_pinned_oracle_text`, and
  `q202_subtype_lords_ii_match_printed_shapes` assert exact identities, costs, types, bodies,
  keywords, subtype/artifact/all-creature filters, source exclusion, deltas, optional
  `AnthemKeyword` grants and presentation lines.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v202/evidence/20261221-034348-q202-red-canaries.log`
  (exit 101; all six canaries failed with `MissingCard` before RON admission).
- Green canary `build/campaign/queue-v202/evidence/20261221-034437-q202-green-canaries.log`
  (exit 0, 6/6).
- Final preparation batch summary
  `build/campaign/queue-v202/evidence/20261221-040321-q202-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 31 focused exact tests, authoring lint, 20 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh during preparation added the 20 batch fingerprint rows and 20 checklist flips
  (7312 -> 7332), no unrelated drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `6c05ec80e6bbde257b377652391ccc9102759830cb7f611a44958cf1a7185308`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence. Accepted non-blocking nits fixed
  without another review: Knight Exemplar ruling-2 wording now distinguishes Knight-specific
  destroy/toughness-0 assertions from shared lethal-damage/deathtouch indestructible coverage;
  `chief_of_the_foundry.ron` comment now cites CR 205.3m for the Construct creature subtype and
  the Artifact card type. Optional evidence polish (explicit Drogskol returned-Spirit anthem
  removal reassertion) deferred after green.
- Combined final batch gate on the unchanged committed product tree `b2659035652dd5d4f9cbd4cfb61e662b932de3c9` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-545c733e-19c5-41cf-8915-ebed77b74906` PASS exit 0
  (`build/campaign/queue-v202/evidence/20261221-042110-q202-gate-batch-v202.log`, summary
  `build/verification-logs/verify-545c733e-19c5-41cf-8915-ebed77b74906/summary.json`). Git diff
  check, Card Data Check and dependency boundary, every package format check, all-target Clippy
  and the full Rust suite passed: **14,792 passed / 0 failed / 1 ignored across 21 suites**. The
  combined gate covers `q202-01-subtype-anthem-lords-ii`, `q202-02-aura-modifiers-ii` and
  `q202-03-snow-activated-cohort` (20 cards). Product commit `b26590356` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b2659035652dd5d4f9cbd4cfb61e662b932de3c9`. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
