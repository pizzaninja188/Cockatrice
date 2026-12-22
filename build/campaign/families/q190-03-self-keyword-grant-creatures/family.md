# Family q190-03-self-keyword-grant-creatures (4 cards)

Cards: Mantis Engine; Wall of Tanglecord; Searchlight Geist; Obscura Initiate.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v190/families/q190-03-self-keyword-grant-creatures/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (all four are empty: no pinned rulings, read from the pinned rulings source rather than assumed); exact print lines in `build/campaign/queue-v190/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all four `PASS` in `build/campaign/queue-v190/revalidation.tsv`. All are Commander-legal normal single-face creatures (Mantis Engine and Wall of Tanglecord are Artifact Creatures; Searchlight Geist and Obscura Initiate are creatures). Obscura Initiate's printed `{1}{W/B}` activation makes its color identity W/U/B as verified by the registry identity test.
- Copy from / differences:
  - Mantis Engine copies Dukhara Peafowl's `{2}` self flying grant and Disciple of the Old Ways's first-strike grant at printed `{2}`, with the printed `{5}` 3/3 colorless Artifact Creature — Insect body.
  - Wall of Tanglecord copies Alabaster Wall's Defender keyword and Frog Butler's self reach grant with printed `{G}` and the 0/6 Artifact Creature — Wall body.
  - Searchlight Geist copies Pestilent Wolf's self Deathtouch grant with printed `{3}{B}`, plus printed Flying and the 2/1 black Spirit body.
  - Obscura Initiate copies Stonefare Crocodile's self Lifelink grant with printed `{1}{W/B}` hybrid cost (either half payable), plus printed Flying and the 2/2 blue Bird Citizen body.
- Reused evidence: shipped self-keyword grant, keyword, hybrid cost payment, cleanup expiry and wrong-color rejection tests cover the shared engines; the new actual-card scenarios distinguish every printed identity, body, keyword, cost including hybrid halves and cleanup/rejection paths.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared activation/keyword display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `mantis_engine.ron`, `wall_of_tanglecord.ron`, `searchlight_geist.ron`, `obscura_initiate.ron`. Direct-RON review maps cover every printed line and primitive path.

## Rules and rulings

CR 702.3 (defender), 702.2 (deathtouch), 702.7 (first strike), 702.9 (flying), 702.15 (lifelink), 702.17 (reach), 107.4e (a hybrid symbol is paid with either half), 903.4 (color identity includes both hybrid halves), 602.1/602.2 (activation and printed costs), 118.3 (mana payment), 611.2a (until-end-of-turn grants) and 514.2 (cleanup expiry).

Pinned rulings disposition: none of the four cards has a pinned ruling. The empty snapshots were read from the pinned rulings input, not assumed.

Definitions are generic over players: every GrantKeywords instruction targets only `EffectSubject::Source` (this creature), leaving all other controlled and opposing creatures unchanged.

## Evidence

- Intended red: `build/campaign/queue-v190/evidence/q190-red-canary-5.log` (Wall of Tanglecord simplest) and `q190-red-canary-6.log` (Obscura Initiate hardest), both exit 101 with `MissingCard` while definitions were staged outside `data/`.
- Green canaries: `evidence/q190-green-canary-5.log` and `q190-green-canary-6.log`, each exit 0, 1/1 passed.
- Focused scenario green: `evidence/scenario-tests.log` (exit 0), 13/13 batch actual-card scenarios including `q190_canary_grant_simplest_wall_of_tanglecord`, `q190_canary_grant_hardest_obscura_initiate`, `q190_self_keyword_grant_mantis_engine_and_searchlight_geist`, `q190_self_keyword_grant_cards_reject_wrong_costs_and_foreign_control` and `q190_all_cards_reject_underfunded_casts_atomically`. Scenarios assert exact cast costs/bodies/types/colors, printed keywords, each self-only grant, white and black hybrid payment for Obscura Initiate, cleanup expiry, other-creature immunity, and atomic rejection of underfunded/colorless/wrong-color/foreign activations.
- Focused registry green: `evidence/registry-tests.log` (exit 0), 5/5 batch tests including `q190_self_keyword_grant_shapes`, including exact costs, GrantKeywords payloads, printed keywords, W/U/B color identity and refreshed fingerprints for all four cards.
- Preparation (`evidence/evidence-preparation.log`, exit 0): formatting checks, canonical card IDs, card conformance, all 18 exact focused tests, authoring lint `-D warnings`, 11 direct-RON maps with executable test references, and idempotent metadata Refresh. Metadata Refresh (`evidence/metadata-refresh.log`, exit 0): 11 fingerprint rows, 11 checklist flips and generated implemented-count update (7156 -> 7167 full; 8 partial unchanged); no unrelated drift. First preparation attempt stopped only at rustfmt ordering in the new test modules; formatting was applied and the rerun passed.
- `git diff --check` passed at freeze (`evidence/git-diff-check.log`, exit 0).
- Independent review round 1 (frozen bundle SHA-256 `ea6c2aa2509badf07ea2fdf4988a886b01cc63ab1a4bddae77da19131056680b`): **APPROVED for reviewed semantics** with no blocking defects and no missing required evidence. Accepted/deferred non-blocking nits: map fixture W/U/B identity attribution belongs to the separately referenced registry identity test; "underfunded" fixture wording for colorless/hybrid cost rejections; no opponent-controlled bystander in addition to same-controller other creature. No semantic or required-evidence changes were made, so no delta review was opened for this family.
- Final combined batch gate on unchanged committed tree `ce0be9e6b834af9f8a160c8f0d9828d16c13609b` via `build/campaign/run-final-gate.sh`: `verify-04c84ca4-3b0d-4c52-a597-0509f9df503f` PASS exit 0 covering all three queue-v190 families (`q190-01-graveyard-bottom-cycle`, `q190-02-artifact-self-sacrifice`, `q190-03-self-keyword-grant-creatures`). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,493 passed / 0 failed / 1 ignored across 21 suites** (the 14,475 q189 baseline plus 18 new q190 tests: 13 scenario, 5 registry). Logs: `build/campaign/queue-v190/evidence/gate-batch-v190.log` / `.exit` and `build/verification-logs/verify-04c84ca4-3b0d-4c52-a597-0509f9df503f/summary.json`. Product commit `ce0be9e6b` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `ce0be9e6b834af9f8a160c8f0d9828d16c13609b`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond the existing shared display surfaces named above).
- Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface).
