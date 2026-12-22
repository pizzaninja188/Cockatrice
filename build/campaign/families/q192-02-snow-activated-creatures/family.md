# Family q192-02-snow-activated-creatures (5 cards)

Cards: Boreal Griffin; Frostpeak Yeti; Grim Draugr; Hailstorm Valkyrie; Pilfering Hawk.

## Sources and preflight

- Pinned source records: `build/campaign/queue-v192/families/q192-02-snow-activated-creatures/source/<oracle_id>.json`; pinned rulings snapshots in the sibling `rulings/` directory (Boreal Griffin 0; Frostpeak Yeti 6; Grim Draugr 6; Hailstorm Valkyrie 5; Pilfering Hawk 5, all 2021-02-05 snow rulings); exact print lines in `build/campaign/queue-v192/cards.tsv` and `families/.../source-index.tsv`.
- Revalidation: all five `PASS` in `build/campaign/queue-v192/revalidation.tsv`. All are Commander-legal normal single-face Snow cards present in the pinned bulk and `cards-validation.xml`, absent from `blocked.tsv`, `queue-exclusions.txt`, `partial-cards.tsv`, maps and the registry, and unchecked in live `CARDS.md`.
- Copy from / differences:
  - Boreal Griffin copies Disciple of the Old Ways' `{M}: GrantKeywords(subject: Source, keywords: [FirstStrike])` with the printed snow `{S}` cost, `Flying` and 3/2 Griffin body plus `Snow` supertype (Rimebound Dead/Chilling Shade snow support).
  - Frostpeak Yeti copies Drownyard Amalgam/Blockade Runner's source-only `ApplyCombatRestriction(cant_be_blocked: true)` with the printed `{1}{S}` cost and Snow 3/3 Yeti body.
  - Grim Draugr copies Flame-Chain Mauler's ordered `PumpTarget(+1/+0, Source)` then `GrantKeywords(Menace, Source)` at printed `{1}{S}`, with Snow 3/2 Zombie Berserker body.
  - Hailstorm Valkyrie copies Chilling Shade's `{S}` self-pump at `{S}{S}` with +2/+2 and the printed `Flying, trample` keywords, Snow Angel Wizard 2/2 body.
  - Pilfering Hawk copies Captain of Umbar's Draw then Discard Program at the printed `{S}, {T}` cost with `Flying` and Snow Bird 1/2 body.
- Reused evidence: `issue_516_snow_mana.rs` proves `{S}`/snow provenance and snow/nonsnow spending preference; `drownyard_amalgam`/`cant_be_blocked_batch` cover source-only unblockable restrictions; `q190` self-keyword grants, `q183`/pump and `loot_activated_batch` cover grants, pumps and private draw/discard; new scenarios distinguish each printed cost, exact snow-only payment, body/keywords/supertype/expiry and foreign/tapped/nonsnow rejection.
- Remaining gaps: none. Manual/GUI acceptance is N/A (no new interactive, networking, privacy or physical-identity surface beyond existing shared mana/activation/target/private-discard display).

## Implementation

Handwritten direct-RON definitions under `tricerules/tricerules-cards/data/`: `boreal_griffin.ron`, `frostpeak_yeti.ron`, `grim_draugr.ron`, `hailstorm_valkyrie.ron`, `pilfering_hawk.ron`. Direct-RON review maps cover every printed line and primitive path.

## Rules and rulings

CR 205.4g (Snow supertype), 107.4h (snow-source `{S}` payment; nonsnow mana cannot pay), 702.9a (flying), 702.19a-b (trample), 702.7a-b (first strike), 702.111a-c (menace), 602.1/602.2 (activated abilities), 118.3 (costs), 701.26 (tap cost), 611.2a/613.4c/514.2 (until-end-of-turn expiry), 509.1b (can't-be-blocked restriction), 121.1/701.9/608.2c (draw then discard in printed order) and 603.2/115.1 (targetless effects). Pinned 2021-02-05 rulings for all five cards confirm snow supertype, `{S}` payment/cost-reduction/reminder semantics; Frostpeak Yeti's ruling that activating after being blocked does not unblock and Grim Draugr's equivalent ruling rely on the shared combat restriction/blocker persistence engine path (already covered by shipped `ApplyCombatRestriction`/menace evidence; no new semantic contract).

## Evidence

- Intended red: `build/campaign/queue-v192/evidence/20261218-105841-342-q192-red-canary.log` (exit 101), simplest Boreal Griffin and hardest Hailstorm Valkyrie canaries failed with `MissingCard` while definitions were staged outside `data/`.
- Green canaries: `evidence/20261218-111335-127-q192-green-canary.log` (exit 0), both exact fully-qualified canaries passed.
- Focused scenario green: `evidence/20261218-120501-243-q192-scenario-tests-round2.log` (exit 0), 19/19 batch actual-card scenarios including snow cast/activation/rejection tests; focused registry green: `evidence/20261218-112936-726-q192-registry-tests.log` (exit 0), 5/5 including identity, snow activation shapes and fingerprints.
- Preparation (`build/campaign/queue-v192/evidence/evidence-preparation.log`, exit 0): workspace formatting checks, canonical card IDs, card conformance, all 24 exact focused tests, authoring lint `-D warnings`, 12 direct-RON maps with executable test references, and idempotent metadata Refresh (12 fingerprint rows and 12 checklist flips; 7180 -> 7192 full, 8 partial unchanged; no unrelated drift). Pre-freeze formatting/Clippy failures were corrected; the post-round-1 rerun passed. `git diff --check` passed at freeze.
- Independent review round 1 (bundle SHA-256 `3b6ce9477df19a80ca530f97d95b22f4c3a09f9667b7bc05ea870ff91dff7491`): **APPROVED for reviewed semantics**, no blocking defects and no missing required evidence. Optional non-blocking nits accepted/deferred (Frostpeak rejection wording/shared annotation coverage, shared block-rejection and mixed-snow evidence, Pilfering Hawk summoning-sickness shared tap-cost evidence). No delta review opened for this family; combined final gate pending.
- Final combined batch gate on unchanged committed tree `e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1` via `build/campaign/run-final-gate.sh`: `verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b` PASS exit 0 covering all three queue-v192 families (`q192-01-damage-activated-permanents`, `q192-02-snow-activated-creatures`, `q192-03-etb-exile-until-leaves`, 12 cards). Git diff check, CardData Check and dependency boundary, every package format check, all-target Clippy and the full Rust suite passed: **14,540 passed / 0 failed / 1 ignored across 21 suites** (the 14,516 q191 baseline plus 24 new q192 tests: 19 scenario, 5 registry). Logs: `build/campaign/queue-v192/evidence/gate-batch-v192.log` / `.exit` and `build/verification-logs/verify-4da217c4-36f6-4051-9a6d-fc6956f2fc5b/summary.json`. Product commit `e40f81a1d` was pushed to `origin/card-campaign`; `git ls-remote` verified remote SHA `e40f81a1d958bf1f5e96b0fc747ae5ae93cf4bc1`. Manual/GUI acceptance is **N/A** (no new interactive, networking, privacy or physical-identity surface beyond existing shared display surfaces).
