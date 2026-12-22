# Handoff after run 107 (queue-v102 delivered)

## Result

Three ready families, nine cards, delivered and pushed on `card-campaign`:

- Commit b134c4e17 (cards), 4d7398251 (evidence) and the handoff commit; each push was verified
  against `origin/card-campaign`, whose head is the handoff commit itself.
- Batch gate: `verify-e026ccf0-3269-4493-a8d9-b662b3cdd392` **PASS exit 0** (`-Side Rust -CardData`),
  one consolidated gate on the reviewed tree; all 27 new tests green inside it.
- Families: `q102-01-devoid-exile` (Complete Disregard, Oblivion Strike, Fanged Flames),
  `q102-02-raid-counters` (Rigging Runner, Storm Fleet Aerialist, War-Name Aspirant),
  `q102-03-sac-cost-removal` (Fiery Conclusion, Spontaneous Combustion, Launch Party).
- `status.tsv` has three verified rows; nine slugs added to `queue-exclusions.txt`.
- No engine, protobuf, relay or client file changed.

## Review rounds

Round 1 found `changes required` in all three families, with the campaign's recurring defect:

- The stale-target tests (families 01 and 03) removed the target with a bare state splice, leaving the
  cast's target receipt current. Both assertions then passed under a silent no-op.
- The War-Name Aspirant persistence canary (family 02) wrote `GameObject::power` directly and re-read
  the same combat map; nothing recomputed characteristics in between.
- All three records claimed delivery and cited a `status.tsv` row that did not exist, and `freeze.py`
  listed the q101 records instead of the q102 ones.

Fixes, each probed against an engine mutation that was then reverted (engine source verified clean):

| Fix | Probe |
|---|---|
| stale-target tests use `move_permanent_to_graveyard`, assert the spent pool, the engine's `fizzles (no legal targets)` log, and a live bystander | disabling the CR 608.2b fizzle branch fails both tests on the log assertion |
| persistence canary shrinks via a layer-7b `ContinuousEffect`, asserts `effective_power`, passes a boundary, rechecks | dropping shrunken blockers from combat makes the canary fail with `Some([])` vs `Some([42])` |
| weak-blocker test reads the published `legal_block_pairs` offer with a legal strong blocker beside the weak one | raising the restriction to `AtMost(2)` withholds nothing and fails the offer assertion |

Round 2 approved all three. Family 03's delta review added two accepted evidence-only nits (a CR cite
and a stack assertion), applied after the r2 freeze; the batch was re-frozen as r3 and family 01's
reviewer confirmed the r3 digest and that only those two family-03 files moved. No third review round
was needed or opened.

## State to resume from

- `card-campaign` == `origin/card-campaign`; worktree clean.
- Queue-v102 is exhausted. The next session expands queue-v103 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532 remain authoritative.
- Ready pool before this batch: 435 cards over 380 shapes; all six scan axes returned no exact-shape
  cohort at 3+, so queue-v103 must again come from `subset_cohorts.py` cores or a new axis.
- Rejected cohorts worth remembering (recorded in `queue-v102/selection.md`): the 14-member
  `choose one —` modal set is not one typed shape; the 13-member flash set and 57-member flying set
  are keyword lists; the six-card "additional cost: sacrifice a creature" set splits because
  `Infernal Plunge` needs mana production in a spell body (a blocked shape) and
  `Demon of Catastrophes` has no removal payload.
- Fingerprint refresh used `card-data-fa4da943-091b-4741-a687-537b9652793f`; the diff was nine rows
  plus the checklist increments, no unrelated drift.

## Notes

- The recurring brief hash line: `rulings.jsonl.gz` is `84f4c793…` on disk and in its own `.meta.json`;
  `3ee07dbf…` appears in no file. Eighth recording.
- `build/campaign/tmp/redprobe/` holds the pre-mutation copies used for the probes; `/tmp/opencode`
  is not writable in this environment.
