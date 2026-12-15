# Handoff after queue-v166 (three families, twelve cards)

## Result

Three ready families, twelve cards, delivered on `card-campaign`:

- `q166-01-land-mana-permanents` — Guildless Commons; Savage Lands; Joiner Adept (3).
- `q166-02-tap-utility-creatures` — Cathartic Adept; Samite Archer; Sigardian Priest;
  Magus of the Arena; Magus of the Disk (5).
- `q166-03-single-target-removal` — Despark; Eliminate; Multiply by Zero; Scar (4).

Product commits `fa5f61328` (card definitions, maps, tests, metadata) and `f61ebf02b`
(test-only removal of a stale negative admission assertion in the existing Arena registry test,
required to admit the reviewed Magus of the Arena reuse witness). Remote `origin/card-campaign`
matched `f61ebf02b4a32f8d5cee4d06b952f0f29e65c753` after the push; this delivery-record commit
follows on the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
review maps, two new test modules and their existing harness registrations, presentation
metadata/checklist refresh, and the one stale existing-test assertion removal. All mechanics
reuse existing typed contracts:
- `EntersTapped`, `WhenSelfEntersBattlefield` with `ChoosePermanents`/`ReturnToOwnersHand` program,
  `ProduceMana` (`{C}{C}` and three fixed colors), and `GrantActivatedAbilityToPermanents` land
  grant;
- `MillTargetPlayer`, `PreventNextDamage`, `DamageTarget`, `Tap` with excluded Human subtype,
  Arena's two-group staged opponent-choice `Tap`/`Fight`, and `DestroyAll` over the artifact/
  creature/enchantment union with `EntersTapped`;
- filtered `Exile`, filtered `Destroy`, `SetBasePowerToughness(0/0)` and
  `PutCounters(MinusOneMinusOne)`.

## Batch gate

`verify-055af513-f263-4dcf-bc47-2e7093dc90ce` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q166-01-land-mana-permanents`..`q166-03-single-target-removal` (12 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.

**13,917 passed / 0 failed / 1 ignored across 21 suites** (the 13,889 baseline plus 28 new q166
tests: 23 scenario, 5 registry; the test-only Arena assertion removal is included). Logs:
`build/campaign/queue-v166/evidence/batch-gate.log` / `batch-gate.exit` and
`build/verification-logs/verify-055af513-f263-4dcf-bc47-2e7093dc90ce/summary.json`.

Prior gate attempts retained: `batch-gate-first-fail.log` (existing Arena registry test's stale
"reuse witness is private" assertion, fixed by `f61ebf02b`), `batch-gate-preflight-fail.log`
(free-space preflight 9.8 GiB < 10 GiB, recovered with documented `cargo clean --profile dev`),
and the outer shell timeout that killed an earlier cold run during Rust tests before a result was
written.

## Review

Round 1 used independent read-only reviewers against frozen bundles:

- `round1-review-bundle-q166-01-land-mana-permanents` — SHA-256
  `e3033c03b91612aff8ead03d808bea27c72f10c9b49cacdf9c5f4747aa9e672c` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred): optional deep program map refs, direct Guildless tapped/actor assertion, assertion
  message wording while exercising the basic Island, optional nested fragment/`may` registry
  assertions.
- `round1-review-bundle-q166-02-tap-utility-creatures` — SHA-256
  `3234d8b23c1403518fd9a44aeac9a4a4bc89cc23758e0de249b72fd8848139bd` — **CHANGES REQUIRED**:
  Magus of the Arena current-power fight was not exercised by q166 actual-card evidence, and
  Sigardian Priest's wrong-actor path was confounded by an illegal target/no mana. Fixed by adding
  the Battlegrowth-after-announcement fight test and providing a legal non-Human target plus
  `{1}` to player 1; also corrected ruling count to 7 and Fight CR citation to 701.14a (RON comment
  only).
- `round1-review-bundle-q166-03-single-target-removal` — SHA-256
  `984628c0d32daa98b24e83050493a52a3c163368e3c6daae1d1a02d2bc6478a3` — **APPROVED for reviewed
  semantics**, no blocking defects. Accepted non-blocking nits fixed without another review
  (citation/wording only): Scar CR 107.4e/layer 7c, Multiply by Zero CR 611.2a/514.2 and 613.4b,
  and Despark/Eliminate copy-difference wording. Optional extra coverage suggestions (Eliminate
  pool-drain/underfunded case) accepted as non-blocking.

Round 2 delta for family 2 (`delta-review-bundle-q166-02-tap-utility-creatures`, SHA-256
`8911433620dc8085c93b64230b3ab057c19ab44f2ee4f4e22a66cc422a522415`) — **CHANGES REQUIRED**: Magus
current-power evidence accepted, but Sigardian wrong-actor rejection still occurred at the
priority gate because player 1 did not hold priority. Round 3 justification (also stated in the
family record): the delta identified a defect that changes test expectations/evidence, which is
the campaign's permitted reason for a third round. Round 3 delta
(`round3-delta-review-bundle-q166-02-tap-utility-creatures`, SHA-256
`1d977168bb6ba064e92696ac8744dc3250630eaf240cfffbb8362091515442c5`) — **APPROVED for reviewed
semantics**, no blocking defects, no missing evidence and no nits. The wrong-actor test now passes
priority once, asserts player 1 holds priority, and requires the exact controller/zone rejection
error with unchanged pools and untapped Priest.

## Evidence

- Queue expansion and revalidation: `build/campaign/queue-v166/selection.md`, `revalidation.tsv`
  (12 cards, all `PASS`), `cards.tsv`, source/rulings snapshots, `revalidate.py`, `focused.json`.
- Canary increments: simplest canaries red 0/3 (`q166-red-simplest-canaries.log`) then green 3/3
  (`q166-green-simplest-canaries.log`); hardest canaries red 0/3
  (`q166-red-hardest-canaries.log`) then green 3/3 (`q166-green-hardest-canaries.log`).
- Remaining six-card increment red (`q166-red-remaining.log`); final-byte dense scenario file
  green **23/23** (`q166-green-scenario.log`); registry **5/5** (`q166-green-registry.log`).
- Preparation (`evidence-preparation.log`): PASS across all workspace format checks, canonical card
  IDs, card conformance baseline, all 28 exact focused tests, authoring lint with `-D warnings`,
  and 4,456 direct-RON review maps with executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside `evidence-preparation.log`):
  12 fingerprint rows, one fragment row (Joiner Adept quoted ability), twelve checklist flips
  (6,827 -> 6,839); no unrelated fingerprint or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS;
  `arena-test-fix.log` PASS for the updated Arena registry test.

## Semantic notes

- Land/mana permanents: Guildless Commons enters tapped, its mandatory trigger chooses a
  controlled land during resolution (self legal per 2020-11-10 ruling; opponent land excluded) and
  it taps for exact `{C}{C}` only after untapping. Savage Lands enters tapped and offers exact B/R/G
  options. Joiner Adept grants each controlled land all five single-color tap options, preserves
  native land abilities, excludes opponent lands/nonlands, and loses the grant when it leaves;
  color identity stays green only.
- Tap utility creatures: Cathartic Adept mills exactly one card from chosen opponent or self with
  summoning sickness/target/control checks. Samite Archer casts for `{1}{W}{U}`, has two separate
  tap abilities (prevention 1 until cleanup; damage 1), shared tap cost, illegal/stale targets.
  Sigardian Priest pays `{1}`+tap and taps only non-Humans, covering the 2016-07-13 mixed-Human
  ruling, illegal/stale/mana/control isolation. Magus of the Arena stages own target then chosen
  opponent's controlled creature, pays `{3}`+tap, fights with current power (Battlegrowth test),
  covers tapped targets, partial illegality (tap remaining, no damage) and both-illegal
  nonresolution (2007-02-01 rulings; target-change ruling N/A). Magus of the Disk enters tapped,
  sweeps artifacts/creatures/enchantments across players, spares lands/planeswalkers/indestructible
  permanents and survives its own sweep when indestructible or regenerated (2013-07-01 ruling).
- Single-target removal: Despark exiles any permanent with mana value >= 4, rejects lower values,
  treats `{X}` as 0 (Endless One at X=4 rejected) and fizzles stale targets. Eliminate destroys a
  creature or planeswalker with mana value <= 3, handles token/`{X}` mana-value-0 rulings, respects
  indestructible, rejects illegal targets and fizzles stale targets. Multiply by Zero sets base
  P/T 0/0 until cleanup, kills at zero toughness, overrides prior base setters and a CDA while
  keeping counters (2026-08-21 ruling), rejects a land and fizzles stale targets. Scar allows
  either `{B/R}` half, annihilates +1/+1 counters, accumulates, kills at zero toughness, rejects a
  land and fizzles stale targets.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared land-mana/bounce, mill,
  prevention/damage, tap, fight, destroy-all, exile, destroy, base-P/T and counter prompts.

## Blocked

No new engine blocker appeared for the selected families and no new blocked rows or capability
issue were filed. Existing `blocked.tsv` rows (#515 through #559) remain unchanged; no blocked
Oracle ID was retried. Unselected candidates that need a standalone public-hand continuous effect
(Revelation; Wandering Eye) or whose two-mana any-color output does not preserve printed Commander
color identity (Sheltered Aerie) were documented in `queue-v166/selection.md` and not selected;
Elite Inquisitor remains blocked (#558).

## State to resume from

Queue-v166 is delivered (three families/twelve cards; the session three-family cap is reached).
The worktree is clean and on `card-campaign`. The prior read-only prep
`build/campaign/next/queue-v166-prep/` listed 46 strict-ready rows; after admitting these twelve,
34 rows remain there, including several already-identified unsupported candidates and old
blockers. Re-scan/revalidate against the live registry, `CARDS.md`, `queue-exclusions.txt` and
`blocked.tsv` and expand under a fresh `build/campaign/queue-v167/` directory. The
`build/campaign/queue-v166/` selection, sources, frozen round-1/delta bundles and evidence are
retained for audit.
