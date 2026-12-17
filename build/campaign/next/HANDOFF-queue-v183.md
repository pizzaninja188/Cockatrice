# Handoff after queue-v183 (three families, 13 cards)

## Result

Three ready families, 13 cards, delivered on `card-campaign`:

- `q183-01-token-creation-spells` (5) — March of the Multitudes; Triplicate Spirits; Spectral
  Procession; Goblin Offensive; Secure the Wastes.
- `q183-02-x-damage-all-spells` (4) — Corrosive Gale; Windstorm; Savage Twister; Starstorm.
- `q183-03-threaten-riders` (4) — Turn Against; Mark of Mutiny; Traitorous Instinct; Lose Calm.

Product commit `f353921631fe2a7bcfbfe2a7467e1bf66b1596db` (13 card definitions, 13 review maps,
two new test modules and their existing harness registrations, 13 presentation fingerprint rows
and 13 checklist flips) was pushed to `origin/card-campaign`; the remote matched that SHA after
the push. This delivery-record commit follows on the same branch. The session's three-family
budget is reached, so this run stops here.

No production engine, protobuf, relay or client code changed. All mechanics reuse existing typed
support:
- Token-creation spells (5): face-level `CreateTokens` using existing registry tokens
  (`spirit_w_1_1_flying`, `soldier_w_1_1_lifelink`, `goblin_r_1_1`, `warrior_w_1_1`), printed
  Convoke on March/Triplicate (including X+convoke and colored/multicolor contributions), printed
  monocolored hybrid `{2/W}x3` on Spectral Procession (all four payment splits), and X counts for
  March/Goblin/Secure.
- X-damage sweeps (4): untargeted `DamageAll(amount: "X", kind: Creature[, required_keywords:
  [Flying]])` over both controllers, exact X=0/positive/underfunded paths, Corrosive Gale's
  Phyrexian `{G/P}` green/life branches with 1-life rejection, and Starstorm's hand-zone
  `Cycling {3}` activation/draw/underfunded/graveyard-reuse rejection.
- Threaten riders (4): `GainControl(UntilEndOfTurn)` + `Untap(Chosen Creature)` + printed rider
  (Turn Against Devoid CDA; Mark of Mutiny +1/+1 counter persisting after control ends;
  Traitorous Instinct +2/+0/haste; Lose Calm haste/menace with single-blocker rejection),
  exact single-creature target, own/untapped target rulings, stale-target fizzle, attachment
  control preservation and cleanup reversion.

## Queue expansion and revalidation

Queue-v182 was already delivered at the starting head. This session created
`build/campaign/queue-v183/` and revalidated all 13 selected cards against the live pinned state
and registry/map/CARDS/exclusions/blocked snapshots. All 13 revalidation checks `PASS`
(`revalidation.tsv`); exact source JSON and pinned-ruling snapshots live under
`build/campaign/queue-v183/families/<family>/`; `cards.tsv` and `selection.md` retain exact pinned
print lines. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` (36,104 XML cards) and
rulings `84f4c793e6d4f6256206b915da007111e1a445fe7cad99147802086454e8a95d`. No previously blocked
Oracle ID was retried; `blocked.tsv` is unchanged and no new blocker or issue was created.

## Batch gate

`verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the reviewed committed tree, one combined full gate
covering `q183-01-token-creation-spells`..`q183-03-threaten-riders` (13 cards): Git diff check,
CardData Check and dependency boundary, every package format check, all-target Clippy and the
full Rust suite. **14,346 passed / 0 failed / 1 ignored across 21 suites** (the 14,319 q182
baseline plus 27 new q183 tests: 22 scenario, 5 registry). Logs:
`build/campaign/queue-v183/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-b85e15df-eaca-4963-8f5b-b8fabaf36c04/summary.json`.

## Review

Round 1 was dispatched as one independent read-only reviewer per frozen family bundle in a
single message:

- `q183-01-token-creation-spells` — round 1 bundle
  `round1-review-bundle-q183-01-token-creation-spells`, SHA-256
  `db35f5fde7a98d925432809d894c0974c23d51ba197c68c2c6c8827dc499b7cd`: **changes required** —
  (1) Spectral Procession hybrid scenario omitted the `{2}{W}{W}` split and did not assert stack
  white color/MV 6 for every split; (2) the shared Convoke mana-ability-timing ruling was
  mis-dispositioned as N/A instead of citing the shared engine guard (`payment/convoke.rs`
  requires an untapped creature at commit; `issue_494_damage_mana.rs` holds a cast open); (3)
  wording nits on March canary map claim, per-card Convoke fixture descriptions, Goblin Offensive
  token display-name clarification, and unbundled attempt-log reference. Fixed: added the fourth
  split with stack color/MV assertions, corrected disposition and wording; reran focused tests,
  maps, preparation. Round 2 delta bundle
  `round2-delta-review-bundle-q183-01-token-creation-spells`, SHA-256
  `951e806fd88104f71a238f1033faafd0a48f78e4cb354ab537896ccb32f2de5c`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nits recorded: the
  family record wording about the unbundled attempt log and the delta-scope note for shared-file
  hunks; evidence-only, no semantic change.
- `q183-02-x-damage-all-spells` — round 1 bundle
  `round1-review-bundle-q183-02-x-damage-all-spells`, SHA-256
  `47d724a617e7dc23bad9024541d6c80f643747bc8a5055d767f885f799f34095`: **changes required** —
  (1) Corrosive Gale map fixture claimed a scope-test block that did not instantiate Corrosive
  Gale, and no positive-X nonlethal Corrosive Gale damage was directly asserted; (2) Savage
  Twister map fixture described the canary's X=2 behavior as the scope test's X=1 behavior; (3)
  optional wording/assertion nits (life-paid stack color, branch-independent underfunded pool,
  non-Cycling map wording, cycling fixture wording, family-record test-name typo). Fixed: added
  the Corrosive Gale X=2 green-block with a surviving 1/4 flyer taking 2 damage and a 2/2 flyer
  dying plus nonflyer/player/life/zone preservation, aligned both map fixtures, added stack
  green color assertion and stronger underfunded pool, fixed wording. Round 2 delta bundle
  `round2-delta-review-bundle-q183-02-x-damage-all-spells`, SHA-256
  `5e399504f816aa9d39cc0a05921181d2ce7a3f742179727e11042fb90fbfb6dd`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nits recorded:
  Windstorm/Savage map wording could assert surviving zones explicitly; `delta.patch` and updated
  `.exit` files were not in the delta manifest (inspected live as exit 0); no semantic change.
- `q183-03-threaten-riders` — round 1 bundle
  `round1-review-bundle-q183-03-threaten-riders`, SHA-256
  `3ce064e52092fb70713433d7a82c1d4bac04f488f68d379af180edf8b0a4de50`: **changes required** —
  (1) Mark of Mutiny and Lose Calm map fixtures cited a cast-test that had no blocks for those
  cards; (2) Turn Against/shape fixture wording over-attributed color identity/every-zone and
  Devoid CDA; (3) optional underfunded target-state strengthening. Fixed: added explicit Mark of
  Mutiny and Lose Calm cast/riders blocks (exact costs, control/untap, counter persistence,
  haste/menace, cleanup reversion), tightened fixture wording and added target-state assertions.
  Round 2 delta bundle `round2-delta-review-bundle-q183-03-threaten-riders`, SHA-256
  `1b6629fe7fbf5f13779ef13e1de2ebc6d6329b1a763b9ce2dbdb334ed8da6429`: **approved for reviewed
  semantics**, no blocking defects or missing evidence. Accepted non-blocking nits recorded:
  underfunded target is injected untapped so the !tapped assertion is not load-bearing; delta
  manifest omits delta.patch; no semantic change.

Only two review rounds were used; no third round was needed. Manual/GUI acceptance is **N/A** for
all three families (no new interactive, networking, privacy or physical-identity surface beyond
existing shared casting/combat/token/zone/life display).

## Evidence

- Canary red (`queue-v183/evidence/q183-red-canaries.log`, exit 101): historical pre-definition
  run; all six simplest/hardest canaries failed with `MissingCard` (0 passed / 6 failed).
- Simplest green (`q183-green-simplest-1.log`..`-3.log`, exit 0): each exact fully-qualified
  canary run `1 passed; 0 failed` (3/3 aggregate). Hardest green
  (`q183-green-hardest-1.log`..`-3.log`, exit 0): each `1 passed; 0 failed` (3/3 aggregate). All
  six canaries green (`q183-green-canaries.log`, exit 0): 6/6.
- Focused final scenario green (`scenario-tests.log`, exit 0): **22/22** actual-card scenarios
  covering all 13 cards. Focused registry green (`registry-tests.log`, exit 0): **5/5**
  identity/shape/fingerprint tests.
- Preparation (`evidence-preparation.log`, exit 0): 27 exact focused tests, workspace formatting
  checks, canonical card IDs, card conformance, authoring lint `-D warnings`, 13 direct-RON
  review maps with executable test references, and idempotent metadata Refresh. Metadata Refresh
  (`metadata-refresh.log`, exit 0): 13 fingerprint rows, 13 checklist flips and generated
  implemented-count update; no unrelated fingerprint, fragment, exception or checklist drift.
  CardData Check validated the complete corpus in the batch gate.
- `blocked.tsv` unchanged; no new blocker or issue created. Queue-v183 local review/evidence
  directories retained under `build/campaign/queue-v183/` (prior round 1 and round 2 delta
  bundles preserved).
- During review, read-only prep for the next queue was written under
  `build/campaign/next/queue-v184-prep/` (30-line all-ready TSV, scan notes): fresh scan reports
  29 strict-ready rows, 14,581 near-miss shapes, 15,893 near-miss cards, 7 layout-ready rows.
  This is unverified prep only, not selected or revalidated.

## Next-session prep

The three-family budget is reached; no fourth family was started. Next session should read live
state from disk, revalidate remaining candidates against the pinned bulk and live
registry/CARDS/blocked/exclusions, and expand under a new `build/campaign/queue-v184/` directory
if fewer than 3 ready families remain in the latest queue selection, using the unverified
`queue-v184-prep` scan as a starting point.
