# q203-01-color-anthem-paragons (5 cards)

Queue-v203 family 1 (multi-clause composition, 5 cards). All five are Commander-legal normal
single-face creatures verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v203/families/q203-01-color-anthem-paragons/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v203/revalidation.tsv` (5 PASS).
Pinned ruling counts: Paragon of Gathering Mists 1; the other four cards 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Paragon of New Dawns | f064e5e3-4772-4f6d-b8fa-4f36d4fcdb42 | Other white creatures you control get +1/+1. / {W}, {T}: Another target white creature you control gains vigilance until end of turn. | `tricerules/tricerules-cards/data/paragon_of_new_dawns.ron`; `authoring/review-maps/paragon_of_new_dawns.json` |
| Paragon of Gathering Mists | 38212d24-40fd-404f-a8bb-24ed0d023fe8 | Other blue creatures you control get +1/+1. / {U}, {T}: Another target blue creature you control gains flying until end of turn. | `tricerules/tricerules-cards/data/paragon_of_gathering_mists.ron`; `authoring/review-maps/paragon_of_gathering_mists.json` |
| Paragon of Open Graves | 39375b5d-f509-4482-8d34-797dae17d38b | Other black creatures you control get +1/+1. / {2}{B}, {T}: Another target black creature you control gains deathtouch until end of turn. | `tricerules/tricerules-cards/data/paragon_of_open_graves.ron`; `authoring/review-maps/paragon_of_open_graves.json` |
| Paragon of Fierce Defiance | 0f94d1a7-351f-4d37-8dab-1ebf2e8ee213 | Other red creatures you control get +1/+1. / {R}, {T}: Another target red creature you control gains haste until end of turn. | `tricerules/tricerules-cards/data/paragon_of_fierce_defiance.ron`; `authoring/review-maps/paragon_of_fierce_defiance.json` |
| Paragon of Eternal Wilds | 942a461a-49aa-4eeb-b399-a2afba41ade9 | Other green creatures you control get +1/+1. / {G}, {T}: Another target green creature you control gains trample until end of turn. | `tricerules/tricerules-cards/data/paragon_of_eternal_wilds.ron`; `authoring/review-maps/paragon_of_eternal_wilds.json` |

## Typed semantics and shipped analogues

Each face is a 2/2 creature with no printed keyword, one `static_01` `AnthemPt` (`delta_power: 1`,
`delta_toughness: 1`) whose `CreatureScopeFilter` is `controller: YouControl`, `exclude_self: true`,
and `matching: (kind: Creature, is_color: Some(<card color>))`, and one `activated_01`
`GrantKeywords` ability with printed presentation line 2:

- **Paragon of New Dawns** (`{3}{W}`, Human Soldier): costs `{W}, {T}`, grants `Vigilance` to
  `Chosen((kind: Creature, controller: You, is_color: Some(White), excluded_objects: [Source]))`.
- **Paragon of Gathering Mists** (`{3}{U}`, Human Wizard): costs `{U}, {T}`, grants `Flying` to
  the blue source-excluding target.
- **Paragon of Open Graves** (`{3}{B}`, Skeleton Warrior): costs `{2}{B}, {T}`, grants
  `Deathtouch` to the black source-excluding target. The asymmetry is the printed activation cost.
- **Paragon of Fierce Defiance** (`{3}{R}`, Human Warrior): costs `{R}, {T}`, grants `Haste` to
  the red source-excluding target.
- **Paragon of Eternal Wilds** (`{3}{G}`, Human Druid): costs `{G}, {T}`, grants `Trample` to the
  green source-excluding target.

Copy-from: Bad Moon / Crusade (color-filtered `AnthemPt`), Aerial Guide / Deserter's Disciple /
Heavenly Qilin (one-target `Chosen` grant with `excluded_objects: [Source]`), Dark Betrayal
(color-filtered `Chosen` creature target), and Disciple of the Old Ways / Thermopod (mana
activated keyword grant). CR 604.2/611.3b (static continuous ability), 613.1f (layer 6 keyword
grant), 613.4c (layer 7c anthem), 109.5 ("you" resolves to source controller), 115.1/601.2c (one
target), 109.5/115.1 ("another" excludes the source), 611.2a/514.2 (until-end-of-turn expiry) and
702.7a / 702.9a-b / 702.2a-c / 702.10a-b / 702.19a-b (vigilance, flying, deathtouch, haste,
trample). No new typed contract, primitive or keyword was added.

## Pinned rulings disposition

- **Paragon of Gathering Mists (1)**: 2014-07-18 — causing a creature to gain flying after it's
  been blocked won't change or undo that block. Exercised by
  `q203_canary_paragons_hardest_paragon_of_gathering_mists_grants_flying_after_block`: a legal
  ground block is declared, then the Paragon grants flying while the block remains in
  `combat.blockers`.
- Paragon of New Dawns, Paragon of Open Graves, Paragon of Fierce Defiance and Paragon of Eternal
  Wilds have zero pinned rulings.

## Shared conformance fixture note

The frozen batch adds one shared test-fixture resource: `rich_board` in
`tricerules/tricerules-core/tests/conformance.rs` now injects `walking_corpse`, a black creature
controlled by player 0. The existing Rich profile already provided controlled creatures of the
white, blue, red and green colors (and grizzly bears in Base), but no controlled black creature,
so the registry conformance baseline could not prepare Paragon of Open Graves's legal
"another target black creature you control" ability. The addition is fixture state only; no
production engine/protobuf/relay/client contract changed, and the conformance baseline did not
change. Per campaign policy this shared-test change makes this family individually gated rather
than sharing the q203-02/q203-03 combined gate.

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q203_batch_a.rs` (registered in
`tricerules-core/tests/scenario.rs`); registry module
`tricerules/tricerules-cards/tests/q203_batch_a.rs` (registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`).

- `q203_canary_paragons_simplest_paragon_of_new_dawns_anthems_and_grants_vigilance`: exact printed
  body, self-exclusion, +1/+1 on another white controlled creature, nonwhite unaffected, exact
  `{W}` activation, tap cost, granted vigilance, cleanup expiry.
- `q203_canary_paragons_hardest_paragon_of_gathering_mists_grants_flying_after_block`: blue anthem
  on the attacker, legal ground block recorded, post-block flying grant, block not undone
  (pinned ruling).
- `q203_paragons_each_card_casts_exactly_and_anthems_only_other_matching_controlled_creatures`:
  table-driven cast of all five exact costs, printed 2/2 bodies, self-exclusion, matching-color
  controlled buddy bonus, nonmatching controlled and opponent matching exclusions, and
  underfunded cast rejection.
- `q203_paragons_activated_abilities_require_another_matching_controlled_target_and_expire`:
  table-driven underfunded activation rejection, tapped-source rejection, no-target/source/
  off-color/opponent target rejections without mana or tap spend, legal activation exact cost,
  only target gains keyword, cleanup expiry.
- `q203_paragons_anthems_stack_and_stop_when_source_leaves`: two copies stack, each affects the
  other but not itself, later entrants see the static anthem, and removing one source removes its
  bonus.
- `q203_paragons_activated_abilities_recheck_stale_and_foreign_targets_at_resolution`: for all
  five Paragons, a targeted creature removed before resolution makes the ability fizzle with no
  keyword granted to source/witness/opponent; a target whose control changes to an opponent before
  resolution likewise makes the ability fizzle and grants no keyword to any creature.
- Registry tests `q203_batch_identity_matches_the_pinned_bulk`,
  `q203_cards_fingerprint_match_pinned_oracle_text`,
  `q203_color_anthem_paragons_match_printed_shapes` and focused conformance
  `registry_execution_matches_reviewed_baseline`.

Manual/GUI acceptance: **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Evidence and delivery

- Red canary `build/campaign/queue-v203/evidence/20261221-054447-q203-red-canaries.log` (exit 101;
  all six batch canaries failed before RON admission; paragon canaries lacked the new card
  characteristics/static behavior before admission).
- Green canary `build/campaign/queue-v203/evidence/20261221-061229-q203-green-canaries.log`
  (exit 0, 6/6).
- Focused scenario after review fixes
  `build/campaign/queue-v203/evidence/20261221-084927-q203-scenario-tests.log` (exit 0, 18/18;
  supersedes the pre-review `20261221-061958` 16/16 run); focused registry
  `build/campaign/queue-v203/evidence/20261221-062329-q203-registry-tests.log` (exit 0, 5/5).
- Focused conformance `build/campaign/queue-v203/evidence/20261221-073114-q203-conformance.log`
  (exit 0) after the one-line Rich-board fixture addition.
- Final preparation batch summary
  `build/campaign/queue-v203/evidence/20261221-085556-q203-prepare.log` (exit 0: formatting,
  canonical IDs, conformance, all 23 focused exact tests, authoring lint, 14 direct-RON maps with
  executable references, idempotent Refresh and refreshed checklist validation).
- Metadata Refresh added 14 fingerprint rows and 14 checklist flips (7332 -> 7346), no unrelated
  drift.

## Review and batch gate

- Round 1 frozen bundle SHA-256
  `5e8871b40413edd128c600e7cad6dd10503da802107900a9ba99d2916abeb022`: **changes required** for
  one blocking required-evidence gap — the activated ability test did not prove stale-target /
  control-change resolution rechecking for the five Paragons. Fixed by adding
  `q203_paragons_activated_abilities_recheck_stale_and_foreign_targets_at_resolution` and
  referencing it from all five review maps. Round-2 delta bundle SHA-256
  `daa3adb52513b47b94a8182802b64a3f02fb9b101b20bc4fd57cd5dfd07879ac`: **approved for reviewed
  semantics**, no blocking defects, no missing required evidence.
- Full batch gate on committed product tree `b798a72e7d8bd25d0730c36e8c70ca5d56897870` via
  `build/campaign/run-final-gate.sh`: passing gate
  `verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe` PASS exit 0
  (`build/campaign/queue-v203/evidence/20261221-091043-q203-gate-batch-v203.log`, summary
  `build/verification-logs/verify-5afde3f5-cb60-484b-b2b9-73737bfdbcfe/summary.json`). Because
  this family introduced the one-line shared conformance fixture change, a full gate (not the
  eligible routine narrow RON gate) was required and passed: Git diff check, Card Data Check and
  dependency boundary, every package format check, all-target Clippy and the full Rust suite
  passed: **14,815 passed / 0 failed / 1 ignored across 21 suites**. The full batch gate covers
  `q203-01-color-anthem-paragons`, `q203-02-attack-trigger-pump-riders` and
  `q203-03-sacrifice-seals` (14 cards). Product commit `b798a72e7` was pushed to
  `origin/card-campaign`; `git ls-remote` verified remote SHA
  `b798a72e7d8bd25d0730c36e8c70ca5d56897870`. Manual/GUI acceptance: **N/A**.
