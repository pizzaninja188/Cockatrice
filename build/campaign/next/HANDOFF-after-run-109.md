# Handoff after run 109 (queue-v104 delivered)

## Result

Three ready families, eleven cards, delivered and pushed on `card-campaign`:

- Commit `a6f19d7e9` (cards, tests, maps, fingerprints, checklist); `origin/card-campaign` head is
  `a6f19d7e99dbcf9c82841b50ff58f4edefaf75d0`, verified with `git ls-remote`.
- Batch gate: `verify-ce28bfcd-6acb-48f4-a482-e7e91186a436` **PASS exit 0** (`-Side Rust -CardData`),
  one consolidated gate on the frozen r3 tree; all 51 q104 test lines green inside it (33 scenario +
  18 registry).
- Families: `q104-01-pump-riders` (Stone Kavu, Pygmy Pyrosaur, Chartooth Cougar, Tyrant of Kher
  Ridges, Viashivan Dragon), `q104-02-discard-additional` (Wild Guess, Waste Away, Electric
  Revelation), `q104-03-etb-modal-choose-one` (Tormentor Exarch, Defiant Ogre, Hooded Assassin).
- `status.tsv` has three verified rows; eleven slugs added to `queue-exclusions.txt`.
- No engine, protobuf, relay or client file changed; `git diff` on `tricerules-core/src/` is empty.

## Review rounds

Round 1 was dispatched to three reviewers in one message; two failed on a transport-level
context-length error (not a content verdict) and one returned `changes required` for family 03 with
three blocking findings:

- the freeze script still pinned the q103 family records, so the q104 records were absent from the
  manifest and snapshot;
- both family-03 RONs undercounted the pinned 2014-11-24 rulings (omitting the mode-choice ruling) and
  cited the wrong CR subrules;
- the Hooded Assassin canary could not distinguish turn history from a live damage tally.

Round 2 re-froze as `r3`, re-dispatched all three reviewers, and verified the fixes. Remaining
findings were evidence-only: CR subrule citations in test comments and records, a tautological hand
assertion, and canary wording. All were fixed and recorded as accepted evidence-only nits; no third
review round was opened, per campaign policy.

## State to resume from

- `card-campaign` == `origin/card-campaign` at `a6f19d7e9` before the evidence commit; worktree clean
  after the evidence commit lands.
- Queue-v104 is exhausted. The next session expands queue-v105 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532 remain authoritative.
- Ready pool before this batch: 416 cards over 363 shapes; every exact-shape scan returned no cohort
  at 3+, so queue-v105 must again come from `subset_cohorts.py` cores or a new axis.
- Rejected cohorts worth remembering (recorded in `queue-v104/selection.md`): the 8-member
  `protection from` set still has only two nameable qualities; `Mardu Outrider` prints only the
  discard cost with no separate payload; the `flash` and `flying` sets are keyword lists; the
  four-card `enchant creature` + pump set fragments across cost and keyword riders.
- Fingerprint refresh used `card-data-d0f17075-a0c3-4aa0-92be-3d6b01d1e654`; the diff was eleven rows
  plus the checklist increments, no unrelated drift.
- Review bundle r1/r2/r3 manifests and snapshots are under `build/campaign/queue-v104/review/`.
- The r3 `defiant_ogre.json` and `chartooth_cougar.json` maps were corrected for dangling and
  mis-scoped fixtures; `check-card-evidence.ps1` reports full-corpus PASS (3749 maps) on the final
  bytes.

## Notes

- The recurring brief hash line: `rulings.jsonl.gz` is `84f4c793…` on disk and in its own
  `.meta.json`; `3ee07dbf…` appears in no file. Tenth recording.
- `build/campaign/tmp/redprobe-q104/` holds the pre-mutation copies used for the probes.
- Charts: `Stone Kavu` and `Viashivan Dragon` print **two** pumps with different printed costs; the
  registry test pins both as separate `activated_abilities` entries so a future single-parameter
  collapse fails.
- The Hooded Assassin canary now proves history-over-tally: it deals exactly lethal damage to a 4/4
  holding a regeneration shield, asserts damage 0 and a surviving history record, then requires the
  destroy mode to accept that zero-damage creature. Mutating the engine predicate to a live
  `damage > 0` tally makes it fail.
- `Wild Guess` and `Electric Revelation` print identical cast text and differ only by flashback; the
  registry test asserts they stay two definitions.
