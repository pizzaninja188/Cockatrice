# Handoff after queue-v167 (three families, eleven cards)

## Result

Three ready families, eleven cards, delivered on `card-campaign`:

- `q167-01-discard-cost-spells` — Mardu Outrider; Honor the God-Pharaoh; Quarrel's End (3).
- `q167-02-mass-damage-sweeps` — Inferno; Bloodfire Colossus; Pestilence Demon; Thrashing Wumpus (4).
- `q167-03-top-of-library-spells` — Uproot; Temporal Spring; Aura Extraction; Disempower (4).

Product commit `654cec128` (card definitions, maps, tests, metadata) was pushed to
`origin/card-campaign`; remote matched `654cec12871a32dab7d73e32e1eee6b3b8f7de11` after the push.
This delivery-record commit follows on the same branch. The session's three-family budget is
reached, so this run stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
review maps, two new test modules and their existing harness registrations, presentation
metadata/checklist refresh, and the eleven-card set were added. All mechanics reuse existing typed
contracts:
- flat mandatory `additional_costs: [DiscardCard]` on cast with vanilla creature body or
  `Draw(2)` then `Amass(Zombie, 1)` / `CreateTokens(human_soldier_w_1_1, 1)`;
- `DamageAll(Creature, amount)` + `DamagePlayer(EachPlayer, amount)` as a spell or as
  `{R}`+`SacrificeSelf`, `{B}`+Flying, or repeatable `{B}` activated abilities;
- `PutInOwnersLibrary(placement: Top)` face-level Programs with Land, AnyPermanent, Enchantment
  plus Cycling {2}, and Artifact-or-Enchantment target filters.

## Queue expansion and revalidation

`build/campaign/queue-v167/` re-scans the remaining pinned Commander-legal normal-layout pool
after the v166 delivery: `scan_ready.py` reports 34 strict-ready rows, 16,065 near-miss cards
across 14,678 shapes, and 6 layout-ready rows. Selected: three strict-ready rows (Mardu Outrider,
Inferno, Uproot) and eight near-miss single-line filter/composition candidates (Honor the
God-Pharaoh, Quarrel's End, Bloodfire Colossus, Pestilence Demon, Thrashing Wumpus, Temporal
Spring, Aura Extraction, Disempower). `revalidation.tsv` records 11 cards, all `PASS`; source and
pinned-ruling snapshots live under `queue-v167/families/<family>/`. Pinned inputs unchanged:
bulk `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Batch gate

`verify-92106ef4-44b8-458a-a9d7-2ef3c22e7d90` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed tree, one combined full gate covering
`q167-01-discard-cost-spells`..`q167-03-top-of-library-spells` (11 cards): CardData, the dependency
boundary, every package format check, all-target Clippy and the full Rust suite.
**13,938 passed / 0 failed / 1 ignored across 21 suites** (the 13,917 baseline plus 21 new q167
tests: 16 scenario, 5 registry). Logs: `build/campaign/queue-v167/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-92106ef4-44b8-458a-a9d7-2ef3c22e7d90/summary.json`.

## Review

Round 1 used independent read-only reviewers against frozen bundles:

- `round1-review-bundle-q167-01-discard-cost-spells` — SHA-256
  `137fd8183ebe7b6c63cd1d9253d387c389b3885ad9cb7e1b78095b21f3560e84` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred): optional direct 0/0-entry ETB observation relies on shipped amass primitive
  evidence; self-discard rejection branch does not reassert `command_index`; tokens are not
  separately asserted untapped.
- `round1-review-bundle-q167-02-mass-damage-sweeps` — SHA-256
  `30c45013ff5df4556b31fa2c277fac324e5ab912411b0dd53f29d107afa013ce` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nit
  (deferred): registry cost assertion's first disjunct for bloodfire_colossus is not ID-guarded;
  scenario evidence still verifies exact `{R}` and self-sacrifice.
- `round1-review-bundle-q167-03-top-of-library-spells` — SHA-256
  `307aa3e46ee205bad8784c9f78f959103caf50eede5927e319711f4cde519b26` — **CHANGES REQUIRED**:
  Aura Extraction's graveyard-cycling rejection test ran after the hand cycle spent the only
  `{2}`, so rejection was confounded with an unpaid cost. Fixed by funding `{2}` again before the
  graveyard attempt and asserting the pool is unchanged, and by asserting discard-as-cost before
  the cycling ability resolves in the canary. Scenario suite rerun green 16/16
  (`q167-green-scenario.log`, `q167-delta-green-aura.log`); full preparation rerun PASS with 21
  exact tests, lint and 4,467 review maps.

Round 2 delta for family 3 (`delta-review-bundle-q167-03-top-of-library-spells`, SHA-256
`e399dd0029a293128c9a9477e3d27056ad6cdff9d001bd1505235749d9bfe186`) — **APPROVED for reviewed
semantics**, no blocking defects and no missing evidence. Optional nit (non-blocking, not
required): explicit pool tuple assertion `(0, 0, 0, 0, 0, 2)`. Two rounds total; no third round.

## Evidence

- Simplest canaries red 0/3 (`q167-red-simplest-canaries.log`) then green 3/3
  (`q167-green-simplest-canaries.log`; first green attempt fixture issue retained as
  `q167-green-simplest-canaries-attempt1.log`); hardest canaries red 0/3
  (`q167-red-hardest-canaries.log`) then green 3/3 (`q167-green-hardest-canaries.log`).
- Remaining five-card increment red (`q167-red-remaining.log`: 10 passed / 6 failed); final dense
  scenario file green **16/16** (`q167-green-scenario.log`; delta rerun
  `q167-delta-green-aura.log`); registry **5/5** (`q167-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace format checks, canonical card
  IDs, card conformance baseline, all 21 exact focused tests, authoring lint with `-D warnings`,
  4,467 direct-RON review maps and executable test references.
- Metadata Refresh (`metadata-refresh.log`, idempotent repeat inside
  `evidence-preparation.log`): 11 fingerprint rows and 11 checklist flips (6,839 -> 6,850); no
  unrelated fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): exit 0, `problems: 0`; `git diff --check` PASS;
  map-evidence subset PASS.

## Semantic notes

- Discard-cost spells: Mardu Outrider mandatory one-other-card discard, atomic rejects, exact
  `{1}{B}{B}`, 5/5 Orc Warrior. Honor the God-Pharaoh `{2}{R}`, discard then Draw(2) and Amass
  Zombies 1; no-Army token is black 1/1 Army with one counter; multiple Armies prompt controller,
  stale choice rejected, chosen non-Zombie Army gains Zombie+counter, others untouched
  (2019-05-03, 2023-06-16 rulings). Quarrel's End draws two and creates exactly one white 1/1
  Human Soldier token.
- Mass-damage sweeps: Inferno instant `{5}{R}{R}` deals 6 to each creature/player, kills 5/5 and
  6/6, leaves 7/7 with 6 marked damage, cleanup clears; casts on opponent's turn. Bloodfire
  Colossus casts 6/6 for `{6}{R}{R}`, rejects unpaid activation, pays `{R}`+sacrifices itself then
  deals 6 to all remaining creatures/players; Pestilence Demon flies as 7/6 for `{5}{B}{B}{B}` and
  for `{B}` deals 1 to all including itself per 2010-06-15 ruling; Thrashing Wumpus is a tap-free
  repeatable `{B}` 1-damage sweep with self-lethal third activation.
- Top-of-library spells: Uproot land-only `{3}{G}`, Temporal Spring any-permanent `{1}{G}{U}`,
  Aura Extraction enchantment `{1}{W}` with cycling `{2}` as an activated ability (pinned
  2008-10-01 ruling; rejected unpaid/non-hand), Disempower artifact-or-enchantment `{1}{W}`; all
  put the target on its owner's library top and fizzle stale targets.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared discard/draw/amass/token,
  mass-damage/activated-damage and placement/cycling prompts.

## Blocked

No new engine blocker appeared and no new blocked rows or capability issue were filed. Existing
`blocked.tsv` rows (#515 through #559) remain unchanged; no blocked Oracle ID was retried.

## State to resume from

Queue-v167 is delivered (three families/eleven cards; three-family cap reached). Worktree is clean
and on `card-campaign` at this delivery record. The queue-v167 scan retained 31 strict-ready rows
in `build/campaign/queue-v167/all-ready.tsv` (34 initially minus the three selected strict-ready
cards), plus near-miss candidates; re-scan/revalidate against the live registry, `CARDS.md`,
`queue-exclusions.txt` and `blocked.tsv` and expand under a fresh `build/campaign/queue-v168/`
directory. The `build/campaign/queue-v167/` selection, sources, frozen round-1/delta bundles and
evidence are retained for audit.
