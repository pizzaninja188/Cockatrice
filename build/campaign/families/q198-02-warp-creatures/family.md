# q198-02-warp-creatures (4 cards)

Queue-v198 family 2 (multi-clause composition, 4 cards). All four are Commander-legal normal
single-face cards verified against pinned bulk SHA-256
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and pinned rulings SHA-256
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`. Exact source/rulings
snapshots live under
`build/campaign/queue-v198/families/q198-02-warp-creatures/source/<oracle_id>.json` and
`rulings/<oracle_id>.jsonl`; revalidation is `build/campaign/queue-v198/revalidation.tsv`
(4 PASS). Pinned ruling counts: Nova Hellkite 0, Mechanozoa 0, Memorial Team Leader 0,
Weftstalker Ardent 0.

| Card | Oracle ID | Printed Oracle text | Typed definition / map |
|---|---|---|---|
| Nova Hellkite | 9635d79e-62ec-4d80-ae37-2793489cc13b | Flying, haste / When this creature enters, it deals 1 damage to target creature an opponent controls. / Warp {2}{R} | `tricerules/tricerules-cards/data/nova_hellkite.ron`; `authoring/review-maps/nova_hellkite.json` |
| Mechanozoa | 1aeb43f7-4d8a-4648-9c13-fd101081b448 | When this creature enters, tap target artifact or creature an opponent controls and put a stun counter on it. / Warp {2}{U} | `.../data/mechanozoa.ron`; `.../review-maps/mechanozoa.json` |
| Memorial Team Leader | c71d3775-0c71-4e37-979d-35e319f357f0 | During your turn, other creatures you control get +1/+0. / Warp {1}{R} | `.../data/memorial_team_leader.ron`; `.../review-maps/memorial_team_leader.json` |
| Weftstalker Ardent | 926d52a5-4db1-46ce-9567-17c28bf56ae7 | Whenever another creature or artifact you control enters, this creature deals 1 damage to each opponent. / Warp {R} | `.../data/weftstalker_ardent.ron`; `.../review-maps/weftstalker_ardent.json` |

## Typed semantics and shipped analogues

- **Nova Hellkite**: `Creature — Dragon` for `{3}{R}{R}`, 4/5, keywords `[Flying, Haste]`,
  `warp_cost: Some("{2}{R}")`. Entry trigger line 2 is `WhenSelfEntersBattlefield` →
  `DamageTarget(amount: Fixed(1), target: ObjectFilter { kind: Creature, controller: Opponent })`
  with one mandatory opponent-creature target group (Shock/Type-2 Phaser target analogue; CR
  603.6a, 120.3, 115.1/608.2b). Warp line 3 is the printed alternative cost and CR 702.185a
  delayed exile/later-turn permission shared with Starfield Shepherd/Knight Luminary/Exalted
  Sunborn. No pinned ruling.
- **Mechanozoa**: `Artifact Creature — Robot Jellyfish` for `{4}{U}{U}`, 5/5,
  `warp_cost: Some("{2}{U}")`. Entry trigger line 1 is `WhenSelfEntersBattlefield` with
  `Tap(Chosen(AnyPermanent, Opponent, permanent_types: [Artifact, Creature]))` then
  `PutCounters(Stun, 1, same chosen)` and one mandatory opponent artifact-or-creature target
  group (Type-2 Phaser tap-plus-stun shape widened to the printed OR type filter; CR 603.6a,
  701.26, 122.1f, 115.1/608.2b, 110.5). Warp line 2 as above. No pinned ruling.
- **Memorial Team Leader**: `Creature — Kavu Soldier` for `{3}{R}`, 4/3,
  `warp_cost: Some("{1}{R}")`. Static ability line 1 is `AnthemPt(filter: CreatureScopeFilter {
  controller: Some(YouControl), exclude_self: true }, condition: Some(ActivePlayer {
  players: Controller }), delta_power: 1, delta_toughness: 0)` (Lumen-Class Frigate
  excluded-self anthem plus the shipped `ActivePlayer` turn condition; CR 611.3/613.1f/613.4c,
  109.5, 60/703.4). Warp line 2 as above. No pinned ruling.
- **Weftstalker Ardent**: `Creature — Drix Artificer` for `{2}{R}`, 2/3,
  `warp_cost: Some("{R}")`. Triggered ability line 1 is
  `WheneverPermanentEntersBattlefield(controller: Controller, filter: PermanentEventFilter {
  exclude_source: true, any_of: [Creature, Artifact] })` → `DamagePlayer(amount: Fixed(1),
  who: EachOpponent)` (Attended Socialite's excluded-self watcher + Electrostatic Field's
  each-opponent damage; CR 603.2/603.6a, 109.5, 120.3, 608.2c). Warp line 2 as above. No pinned
  ruling.

All Warp cards use the existing `CardFace::warp_cost` field and shared CR 702.185 cast method;
no new typed contract, primitive, keyword or presentation shape was added. Maps cover every raw
printed line and point the Warp reminder line at `/faces/0/warp_cost`; no tokens are referenced.
Manual/GUI acceptance is **N/A** (shared engine surfaces only; no new interactive, networking,
privacy or physical-identity path).

## Actual-card evidence

Scenario module `tricerules/tricerules-core/tests/scenario/q198_batch_a.rs` (18 tests in batch),
registered in `tricerules-core/tests/scenario.rs`; registry module
`tricerules/tricerules-cards/tests/q198_batch_a.rs` (5 tests), registered in
`tricerules-cards/tests/suites/mechanic_registry.rs`.

- `q198_canary_warp_simplest_nova_hellkite`: casts Nova for `{3}{R}{R}`, resolves a 4/5 Flying
  Haste body, entry trigger rejects own creature, land and player, deals exactly 1 damage to one
  opponent creature, and a stale entry target fizzles without damaging a bystander.
- `q198_canary_warp_hardest_weftstalker_ardent`: casts for `{2}{R}` as a 2/3; its own entry does
  not damage the opponent, while another controlled creature entering deals exactly 1 damage.
- `q198_mechanozoa_taps_stuns_artifact_or_creature`: casts for `{4}{U}{U}` as a 5/5; entry trigger
  rejects own creature/artifact, opponent land and player; taps an opponent artifact and adds a
  stun counter there, handles an already-tapped opponent creature with unchanged untap and stun
  removal, and a stale target fizzles.
- `q198_memorial_team_leader_during_turn_anthem_and_warp`: casts for `{3}{R}` as a 4/3; other
  controlled creatures get +1/+0 during its controller's turn only, self/opponent creatures are
  unaffected, the anthem is off on the opponent's turn, returns on the next own turn and ends
  when the source leaves.
- `q198_weftstalker_ardent_entry_trigger_scope_and_warp`: casts for `{2}{R}`, a controlled land
  does not trigger, another controlled creature and another controlled artifact each deal 1,
  an opponent's creature does not trigger, and a three-player game deals 1 damage to each
  opponent while leaving the controller at 20.
- `q198_warp_costs_lifecycle_and_delayed_exile`: for all four cards exercises the exact printed
  Warp cost, entry resolution (including target choice), the end-step exile trigger, the
  later-turn exile cast permission and exact normal printed cost recast with permission
  consumption.
- `q198_warp_cards_reject_underfunded_warp_costs_atomically`: each card rejects an underfunded
  Warp cast without spending mana or changing its hand/stack.
- `q198_all_cards_reject_underfunded_casts_atomically`: shared 11-card normal cast matrix includes
  all four Warp creatures.

Registry: `q198_batch_identity_matches_the_pinned_bulk`,
`q198_cards_fingerprint_match_pinned_oracle_text`, and `q198_warp_creatures_shapes` assert exact
printed identity, costs, colors, bodies, keywords, fingerprints, four exact `warp_cost` strings,
Nova's 1-damage opponent-creature trigger, Mechanozoa's artifact-or-creature target/Tap/Stun
effects, Memorial's `ActivePlayer` excluded-self `AnthemPt`, and Weftstalker's excluded-self
`any_of` Creature/Artifact watcher with `EachOpponent` damage.

## Presentation and evidence

Preparation and focused evidence (review/gate verdicts appended after those steps):
- Intended red canary `build/campaign/queue-v198/evidence/20261219-031944-881-q198-red-canary.log`
  (cargo test exit 101; all six batch canaries failed with `MissingCard` before RON admission;
  `red-canary.exit` records wrapper exit 1).
- Green canary `build/campaign/queue-v198/evidence/20261219-032904-226-q198-green-canary.log`
  (exit 0, 6/6).
- Focused scenario `build/campaign/queue-v198/evidence/20261219-041347-310-q198-scenario-tests.log`
  (exit 0, 18/18).
- Focused registry `build/campaign/queue-v198/evidence/20261219-034559-277-q198-registry-tests.log`
  (exit 0, 5/5).
- Metadata Refresh `card-data-27c85af6-222a-49fe-9cef-644305972a55` added 14 fingerprint rows
  (one per printed face) and 11 checklist flips (7252 → 7263 full, 8 partial unchanged), with no
  unrelated drift.
- Review map evidence check `build/campaign/queue-v198/evidence/20261219-034835-056-q198-map-evidence-check.log`
  (exit 0; 11 maps and executable references).

Preparation `prepare-card-batch-ba7cdb9e-78d2-4a6b-9e02-dbf9bac7309f` /
`card-evidence-e14c536d-cc79-4e43-bdb2-218d15de5f44` (exit 0; `build/campaign/queue-v198/evidence/prepare-summary.log`
and `prepare.exit`): every package format check, canonical card IDs, card conformance, all 23
focused tests (18 scenario, 5 registry), authoring Clippy lint, 11 direct-RON maps with
executable references, and idempotent Refresh `card-data-3ce150ea-83a3-4a00-a3ef-ebaca63ee87c`
(byte-identical metadata/checklist) passed. `git diff --check` passed at freeze.

## Review

Round 1 review of the frozen batch bundle (`build/campaign/queue-v198/review/round1-review-bundle-q198-02-warp-creatures/`,
bundle SHA-256 `c45d1947b7d30923ac787785d556d976ece4f4c53a49f75d882098551dcd6b0e`): **approved for reviewed semantics**, no blocking defects and no missing
required evidence. Reviewers verified manifest row hashes and recomputed pinned-source
fingerprints/source/rulings snapshots inspection-only. Accepted non-blocking nits:
- Warp lifecycle test bumps `turn_instance` directly; same-turn/foreign permission denial relies
  on unchanged shared warp tests (reuse-only scope).
- Intermediate registry log predates dead-code cleanup; final prepare reran all tests cleanly.
The final preparation run (`prepare-summary.log`, `prepare.exit`) re-ran all 23 focused tests,
format, lint, map evidence and idempotent Refresh on the frozen content after formatting/lint
cleanup; earlier focused logs predate that cleanup and remain as intermediate evidence only.
No delta review was required (only evidence/wording nits were accepted).

Final combined batch gate on the unchanged committed product tree `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` via `build/campaign/run-final-gate.sh`:

- Passing combined gate `verify-8004f167-dca0-4817-b47c-2459d2cfb33c` PASS exit 0:
  `build/campaign/queue-v198/evidence/gate-batch-v198.log` / `.exit`, summary
  `build/verification-logs/verify-8004f167-dca0-4817-b47c-2459d2cfb33c/summary.json`.
  Git diff check, Card Data Check and dependency boundary, every package format check,
  all-target Clippy and the full Rust suite passed: **14,693 passed / 0 failed / 1 ignored
  across 21 suites** (the 14,670 q197 baseline plus 23 new q198 tests: 18 scenario, 5 registry).
  The combined gate covers `q198-01-station-spacecraft`,
  `q198-02-warp-creatures` and `q198-03-split-spells` (11 cards). Product commit
  `4cef0f9bd0025a4ff0f4df498c78b36e0770f0c1` was pushed to `origin/card-campaign`;
  `git ls-remote` verified that remote SHA. Manual/GUI acceptance: **N/A** (shared engine
  surfaces only; no new interactive, networking, privacy or physical-identity path).
