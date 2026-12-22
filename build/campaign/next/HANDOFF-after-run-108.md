# Handoff after run 108 (queue-v103 delivered)

## Result

Three ready families, ten cards, delivered and pushed on `card-campaign`:

- Commit `85a598ac3` (cards and tests), `1def96b8a` (evidence records); `origin/card-campaign` head is
  `1def96b8af0aed289d5f9c3f1497b87cec046370`, verified with `git ls-remote`.
- Batch gate: `verify-ba62bee3-2ada-4b4f-a250-dfcca5323fd9` **PASS exit 0** (`-Side Rust -CardData`),
  one consolidated gate on the frozen r3 tree; all 32 new tests green inside it
  (22 scenario + 10 registry).
- Families: `q103-01-modal-one-or-both` (Subtle Strike, Winterflame, Artful Takedown,
  Crush Contraband), `q103-02-any-color-rocks` (Signpost Scarecrow, Energy Refractor, Crossroads
  Candleguide), `q103-03-end-step-elementals` (Arc Runner, Groundbreaker, Spark Trooper).
- `status.tsv` has three verified rows; ten slugs added to `queue-exclusions.txt`.
- No engine, protobuf, relay or client file changed; `git diff` on `tricerules-core/src/` is empty.

## Review rounds

Round 1 found `changes required` in all three families, with a consistent defect class:

- Family 01: the freeze bundle omitted the q103 family records; the Winterflame and Subtle Strike
  illegal-target ruling claims were attributed to the Crush Contraband test, which never casts either
  card; the Subtle Strike canary could not see a no-op pump (2/2 with one counter passes whether the
  -1/-1 lands or not); the single-mode negatives asserted on a creature never supplied as a target;
  the stale-target test never proved the enchantment mode fizzled; Artful Takedown had zero
  actual-card execution.
- Family 02: the "declined optional target" test never seeded a graveyard card, so nothing could be
  declined and a `min: 0 → min: 1` mutation would pass; the family record claimed four registry tests
  where three exist.
- Family 03: the family record claimed four registry tests where three exist and cited `513.1a/513.2`
  (513.1a is the end-of-turn errata note; 513.2 is about entering during the end step) and `702.15e`
  (multiple lifelink sources) for the wrong rules; the archived mutation bytes were incomplete.

Fixes, each probed against a mutation that was then reverted (engine source verified clean):

| Fix | Probe |
|---|---|
| Subtle Strike canary asserts effective `(2,2)` | `PumpTarget(-1,-1) → (0,0)` fails `3/3 vs 2/2` |
| Winterflame/Subtle Strike stale-mode tests cast their own card on two creatures and remove one target | resolution `all(...) → any(...)` fails `0 vs 2` damage |
| Crossroads Candleguide decline test seeds a legal card and answers with an empty target list | `min: 0 → min: 1` fails `target group cardinality is invalid` |
| Crush Contraband stale-target test asserts the departed enchantment stays in the graveyard | (inspection; the r1 test only proved the artifact half) |

Round 2 approved families 02 and 03. Family 01's delta found only review-map fixture attributions and
two wording nits; those were fixed as accepted evidence-only nits per campaign policy, with no third
review round.

## State to resume from

- `card-campaign` == `origin/card-campaign`; worktree clean.
- Queue-v103 is exhausted. The next session expands queue-v104 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532 remain authoritative.
- Ready pool before this batch: 426 cards over 372 shapes; every exact-shape scan returned no cohort
  at 3+, so queue-v104 must again come from `subset_cohorts.py` cores or a new axis.
- Rejected cohorts worth remembering (recorded in `queue-v103/selection.md`): the 38-member
  `choose one or both` set is not one typed shape; `Urn of Godfire` and `Stonework Packbeast` drop out
  of the `{2}: add any color` cohort on rider shape; the 14-member end-step-sacrifice set is mostly
  keyword-list or reanimation compositions; `Arcum's Astrolabe` prints `{S}`.
- Fingerprint refresh used `card-data-a35e2c35-38df-4f68-b315-dc0ebc0a99b8`; the diff was ten rows
  plus the checklist increments, no unrelated drift.
- `git diff --check` on the staged card commit was clean. The evidence commit contains two generated
  scan text files with a blank line at EOF and one line of trailing whitespace
  (`multi_clause.txt`, `profile.txt`); they are read-only scan output under `build/campaign` and were
  not rewritten.

## Notes

- The recurring brief hash line: `rulings.jsonl.gz` is `84f4c793…` on disk and in its own
  `.meta.json`; `3ee07dbf…` appears in no file. Ninth recording.
- `build/campaign/tmp/redprobe-q103/` holds the pre-mutation copies used for the probes;
  `/tmp/opencode` is not writable in this environment.
- The engine's optional-target model is `min: 0` on the target group, not a declinable trigger:
  `ChooseTriggerTarget { decline: true }` is rejected with "trigger is not optional" for these
  printed triggers. That is a contract worth remembering for future "up to one target" ETB cards.
