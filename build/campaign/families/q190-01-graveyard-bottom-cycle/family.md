# Family q190-01-graveyard-bottom-cycle (3 cards)

Cards: Junktroller; Reito Lantern; Reito Sentinel.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v190/families/q190-01-graveyard-bottom-cycle/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all three are empty: no pinned rulings for Junktroller, Reito Lantern or Reito Sentinel, read from the pinned rulings source rather than assumed); exact print lines in `build/campaign/queue-v190/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all three `PASS` in `build/campaign/queue-v190/revalidation.tsv` (exact pinned name, Oracle ID, cost, type line, printed P/T, mana value, colors, color identity, layout, Commander legality, normalized Oracle lines, XML presence, single-face, no registry/map/partial/blocked/exclusion/checklist collision). All are Commander-legal normal single-face colorless Artifacts (Junktroller and Reito Sentinel are Artifact Creatures with Defender; Reito Lantern has no body).
- Copy from / differences:
  - All three reuse Hoverstone Pilgrim / Cogwork Archivist's `MoveGraveyardCards(filter: (owner: AnyPlayer), destination: LibraryBottom)` operation with a mandatory one-card graveyard target and each printed cost: Junktroller `{T}`, Reito Lantern `{3}`, Reito Sentinel `{3}`.
  - Junktroller is the printed `{4}` 0/6 Golem with Defender (Alabaster Wall keyword).
  - Reito Lantern is the printed `{2}` colorless Artifact with no body, keyword or other ability.
  - Reito Sentinel is the printed `{3}` 3/3 Construct with Defender and Drownyard Amalgam's exact `WhenSelfEntersBattlefield` `MillTargetPlayer(count: 3, target: (kind: AnyPlayer))` entry trigger.
- Reused evidence: shipped Hoverstone Pilgrim/Cogwork Archivist graveyard-to-bottom move, Alabaster Wall Defender and Drownyard Amalgam target-player mill tests cover the shared engines; the new actual-card scenarios distinguish every printed identity, cost, tap lockout, owner-library destination, stale shared-target fizzle, mill count/short-library and illegal-target paths.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared activation/targeting/graveyard/library-order display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `junktroller.ron`, `reito_lantern.ron`, `reito_sentinel.ron`. Direct-RON review maps cover every printed line and primitive path.

## Rules and rulings

CR 702.3 (defender), 603.6a (entry trigger), 115.1 (target player), 701.17a-b (mill; a short library mills as many cards as possible), 602.1/602.2 (activation and printed costs), 118.3 (mana and tap payment), 400.2/404.1 (public graveyard) and 608.2b (stale target).

Pinned rulings disposition: none of the three cards has a pinned ruling. The empty snapshots were read from the pinned rulings input, not assumed.

Definitions are generic over players: graveyard filter `owner: AnyPlayer` moves the target card to its owner's library bottom regardless of who controls the source; tap and mana costs are paid at activation.

## Evidence

- Intended red: `build/campaign/queue-v190/evidence/q190-red-canary-1.log` (Reito Lantern simplest) and `q190-red-canary-2.log` (Reito Sentinel hardest), both exit 101 with `MissingCard` while definitions were staged outside `data/`.
- Green canaries: `evidence/q190-green-canary-1.log` (Reito Lantern simplest) and `q190-green-canary-2.log` (Reito Sentinel hardest), each exit 0, 1/1 passed.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 13/13 batch actual-card scenarios including `q190_canary_bottom_simplest_reito_lantern`, `q190_canary_bottom_hardest_reito_sentinel`, `q190_bottom_cycle_junktroller_taps_and_any_graveyard_card_moves`, `q190_bottom_cycle_rejects_illegal_targets_and_fizzles_a_stale_target` and `q190_all_cards_reject_underfunded_casts_atomically`. Scenarios assert exact cast costs and printed bodies/keywords, both graveyard owners' destinations, strict activation costs and Junktroller tap lockout, illegal/missing/foreign-player (holding priority with `{3}` funded) targets, underfunded `{3}` activation rejection for Reito Lantern/Reito Sentinel, stale shared-target fizzle (moved once), Reito Sentinel target-player mill of three leaving the fourth on top with invalid-player rejection and short-library handling, and atomic underfunded-cast rejection.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 batch tests including `q190_batch_identity_matches_the_pinned_bulk`, `q190_bottom_cycle_shapes` and `q190_cards_fingerprint_match_pinned_oracle_text`.
- Preparation (`evidence/evidence-preparation.log`, exit 0): formatting checks, canonical card IDs, card conformance, all 18 exact focused tests, authoring lint `-D warnings`, 11 direct-RON maps with executable test references, and idempotent metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist flips and generated implemented-count update (7156 -> 7167 full; 8 partial unchanged); no unrelated drift. First preparation attempt stopped only at rustfmt ordering in the new test modules; formatting was applied and the rerun passed.
- `git diff --check` passed at freeze (`evidence/git-diff-check.log`, exit 0).
- Independent review round 1 (frozen bundle SHA-256 `cc12510d3d1c8a063af8ee5fa63d44c2fd2150783751852eed6c33e6a9f28c02`): **CHANGES REQUIRED** for missing/vacuous foreign-activation evidence, missing underfunded `{3}` activation rejections and a Junktroller map fixture `{2}` typo; all fixed (funded player 1 with priority passes, atomic underfunded rejections, unpaid tap assertions, map fixture `{4}`/LIFO wording, short-library graveyard membership). Independent delta review round 2 (frozen bundle SHA-256 `d195238f58154ad06e8fdef39315ccf4f94e7c72ec2b07afb04d08f73a699fab`): **APPROVED for reviewed semantics**, no blocking defects, no missing required evidence. Accepted/deferred non-blocking nits: Reito Sentinel controller-scope mill is covered by shared AnyPlayer mill evidence and registry target kind; delta record-description discrepancy about `.ron` comment timing was corrected in `round1-findings.md`; Reito Sentinel fixture wording about sharing the fizzle path refers to the shared test function. Round 1/2 findings and fixes are recorded in `build/campaign/queue-v190/round1-findings.md`.
- Final combined batch gate on unchanged committed tree `ce0be9e6b834af9f8a160c8f0d9828d16c13609b` via `build/campaign/run-final-gate.sh`: `verify-04c84ca4-3b0d-4c52-a597-0509f9df503f` PASS exit 0 covering all three queue-v190 families (`q190-01-graveyard-bottom-cycle`, `q190-02-artifact-self-sacrifice`, `q190-03-self-keyword-grant-creatures`). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,493 passed / 0 failed / 1 ignored across 21 suites** (the 14,475 q189 baseline plus 18 new q190 tests: 13 scenario, 5 registry). Logs: `build/campaign/queue-v190/evidence/gate-batch-v190.log` / `.exit` and `build/verification-logs/verify-04c84ca4-3b0d-4c52-a597-0509f9df503f/summary.json`. Product commit `ce0be9e6b` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `ce0be9e6b834af9f8a160c8f0d9828d16c13609b`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
- Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface).
