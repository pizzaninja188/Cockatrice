# Handoff after queue-v170 (three families, twelve cards)

## Result

Three ready families, twelve cards, delivered on `card-campaign`:

- `q170-01-kicked-entry-counters` — Urborg Skeleton; Kavu Aggressor; Ardent Soldier;
  Pincer Spider (4).
- `q170-02-converge-entry-counters` — Rancorous Archaic; Tajuru Stalwart; Skyrider Elf;
  Woodland Wanderer (4).
- `q170-03-cycle-discard-pump` — Flameblade Adept; Grisly Survivor; Hekma Sentinels;
  Shadowstorm Vizier (4).

Product commit `45c5c4d18` (card definitions, maps, tests, metadata) was pushed to
`origin/card-campaign`; remote matched
`45c5c4d1877f98cddebbab040d2d7d0c080e1960` after the push. This delivery-record commit follows on
the same branch. The session's three-family budget is reached, so this run stops here.

No production engine, protobuf, relay or client file changed. Only handwritten RON definitions,
review maps, two new test modules and their existing harness registrations, presentation
metadata/checklist refresh were added. All mechanics reuse existing typed contracts:
- kicked entry counters: Kicker cast-cost group plus
  `EntersWithCounters(PlusOnePlusOne, 1, cast_cost_condition: kicker)` on Urborg Skeleton
  (`{B}: Regenerate`, Kicker `{3}`), Kavu Aggressor (`cant_block`, Kicker `{4}`), Ardent Soldier
  (`Vigilance`, Kicker `{2}`) and Pincer Spider (`Reach`, Kicker `{3}`);
- converge entry counters: `EntersWithCounters(PlusOnePlusOne,
  Count(ManaColorsSpentToCast))` on Rancorous Archaic (Reach/Trample), Tajuru Stalwart,
  Skyrider Elf (Flying, `{X}{G}{U}`, 0/0) and Woodland Wanderer (Vigilance/Trample);
- cycle/discard pump: `WheneverPlayerDiscardsCard(Controller)` plus self `PumpTarget` on
  Flameblade Adept (Menace, +1/+0), Grisly Survivor (+2/+0), Hekma Sentinels (+1/+1) and
  Shadowstorm Vizier (Flying, +1/+1).

## Queue expansion and revalidation

`build/campaign/queue-v170/` expands from the read-only `build/campaign/next/queue-v170-prep/`
scan (30 strict-ready rows, 16,044 near-miss cards across 14,669 shapes, 6 layout-ready rows).
Selected: three reuse-only multi-clause cohorts (12 cards) whose missing printed line mapped to
shipped typed support and whose other printed clauses were already shipped. `revalidation.tsv`
records 12 cards, all `PASS`; source and pinned-ruling snapshots live under
`queue-v170/families/`. Pinned inputs unchanged: bulk
`1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6` and rulings
`84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

No blocked candidate was retried; `blocked.tsv` rows #515 through #560 remain authoritative and
unchanged, and no new capability blocker was filed (no engine change was needed or attempted).

## Batch gate

`verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c` PASS exit 0 via
`build/campaign/run-final-gate.sh` on the frozen reviewed committed tree, one combined full gate
covering `q170-01-kicked-entry-counters`..`q170-03-cycle-discard-pump` (12 cards): CardData, the
dependency boundary, every package format check, all-target Clippy and the full Rust suite.
**14,002 passed / 0 failed / 1 ignored across 21 suites** (the 13,980 baseline plus 22 new q170
tests: 17 scenario, 5 registry). Logs: `build/campaign/queue-v170/evidence/batch-gate.log` /
`batch-gate.exit` and
`build/verification-logs/verify-6fe41634-7d6b-46d3-9d6f-86b0862a567c/summary.json`.

## Review

Round 1 used independent read-only reviewers against three frozen bundles:

- `round1-review-bundle-q170-01-kicked-entry-counters` — SHA-256
  `dbbad10ffd6b1d00ef007c193bddab09ee383df32868b807064606765249182b` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred/attribution-only): the Urborg Skeleton map's `AbilityCost::Mana` reference points to
  `/faces/0/activated_abilities/0` instead of `/costs/0` (it resolves under the validator and is
  not materially misleading), and Pincer Spider's Reach scenario asserts the legal blocker pair
  rather than also declaring the block through resolution (it still directly proves Reach at the
  engine block-legality surface).
- `round1-review-bundle-q170-02-converge-entry-counters` — SHA-256
  `8cc3cb006c48502e78f4beb3e0dd2e4c889ca2a644ba66d50493f0ad80d42dc6` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred): the four maps omit the outer `Amount::Count` primitive reference while span coverage
  and typed paths are valid (Skyreach Manta likewise omits it), and the illegal-payment scenario
  does not add a separate Skyrider Elf case because shared cast validation and its exact-pool
  X/colored-cast scenarios cover the semantics.
- `round1-review-bundle-q170-03-cycle-discard-pump` — SHA-256
  `ad82d5ca2f7bfab6b3f8c81f00fab7fccc06e71eef7ffdb6cb355e532ee35fc5` — **APPROVED for reviewed
  semantics**, no blocking defects and no missing required evidence. Accepted non-blocking nits
  (deferred): the two-card discard scenario asserts the doubled final pump without a separate
  two-trigger stack count, and the cleanup-discard scenario does not reassert
  `turn_step == Cleanup` after resolving the trigger (the pre-resolution cleanup state and
  other trigger-count assertions still cover the behavior).

No semantic rework and no delta round was required; all three frozen bundles remain the reviewed
product bytes in commit `45c5c4d18`.

## Evidence

- Canary red (`q170-red-canaries.log`, exit 101): all six simplest/hardest canaries failed with the
  intended `MissingCard` before any q170 definition existed; canary green on the six canary
  definition bytes (`q170-green-canaries.log`) **6/6**.
- Final test-byte focused red (`q170-red-final-scenario.log`, exit 101): all twelve new
  definitions temporarily absent and restored byte-identically (SHA-256 checked); 15 of 17
  scenario tests failed with `MissingCard`/the dev-move registry lookup. The two passing tests are
  the illegal-payment/kicker rejection scenarios whose `is_err()` also accepts `MissingCard`.
  Final green: scenario **17/17** (`q170-green-scenario.log`) and registry **5/5**
  (`q170-green-registry.log`).
- Preparation (`evidence-preparation.log`, exit 0): all workspace formatting checks, canonical
  card IDs, card conformance baseline, all 22 exact focused tests, authoring lint with
  `-D warnings`, 12 direct-RON review maps with executable test references, and idempotent
  metadata Refresh.
- Metadata Refresh (`metadata-refresh.log`, exit 0; idempotent repeat inside
  `evidence-preparation.log`): 12 fingerprint rows and 12 checklist flips; no unrelated
  fingerprint, fragment or checklist drift.
- Presentation audit (`presentation-audit.log`): PASS `problems: 0`; `git diff --check` PASS
  (`diff-check.log`); map-evidence subset PASS for the 12 maps (`map-evidence-subset.log`).

## Semantic notes

- Kicked entry counters: all four actual cards cast unkicked and kicked at exact printed totals
  (`{B}`+`{3}`, `{2}{R}`+`{4}`, `{1}{W}`+`{2}`, `{2}{G}`+`{3}`), get exactly one +1/+1 counter
  iff kicked, reject an unpayable kicker while preserving hand/pool/battlefield, and gain no
  counter on non-cast entry. Urborg Skeleton's `{B}` regeneration shields lethal Lightning Bolt
  (tapped, shield consumed, damage cleared); Kavu Aggressor is excluded from legal blocks and a
  forced block is rejected; Pincer Spider blocks Storm Crow; Ardent Soldier attacks untapped.
  Pinned 2024-11-08 copy-permanent/copy-spell branches are shared cast-cost receipt contract
  behavior and are recorded N/A.
- Converge entry counters: counters equal colors of mana actually spent; colorless is not a
  color; Rancorous Archaic tests 0/1/5 colors, Tajuru Stalwart 1/2/3, Skyrider Elf `X=0` two
  colors (2/2) and `X=3` five colors (5/5), Woodland Wanderer 1/4. Tajuru Stalwart cast free via
  Maelstrom Colossus Cascade enters as a 0/1 with zero counters; non-cast entry has zero counters
  and Skyrider Elf's 0/0 dies. Illegal payments preserve state.
- Cycle/discard pump: cycling is discarding and the trigger fires once per cycled card, resolving
  above the cycling ability before its draw; Menace/Flying and printed bodies are asserted;
  Careful Study discarding two cards yields two pumps; an opponent's Thrill of Possibility discard
  does not trigger; cleanup-step discards still trigger and resolve during cleanup; pumps expire
  at cleanup.
- Manual/GUI acceptance is **N/A**: no interactive, networking, privacy, hidden-information client
  or physical-identity surface changed beyond existing shared cast-cost/entry-replacement/
  discard-trigger prompts.

## State to resume from

Queue-v170 is delivered (three families/twelve cards; three-family cap reached). Worktree is clean
and on `card-campaign` at this delivery record. Read-only next-queue preparation from the current
registry is under `build/campaign/next/queue-v171-prep/` (30 strict-ready rows, 16,036 near-miss
cards across 14,670 shapes, 6 layout-ready rows; see its `all-ready.tsv`, `near-miss.tsv`,
`layout-ready.tsv`, `README.md`, `triage-leads.md`, `candidate-packet.md`, `preliminary-checks.md`
and `analogue-notes.md` for preliminary leads, including staged drafts under `staging/`).
Re-scan/revalidate against the live registry, `CARDS.md`, `queue-exclusions.txt` and updated
`blocked.tsv` before selecting; expand under a fresh `build/campaign/queue-v171/` directory. The
`build/campaign/queue-v170/` selection, sources, review bundles and evidence are retained for
audit.
