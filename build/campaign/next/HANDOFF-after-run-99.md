# Handoff after run 99 — three families delivered with objective-completeness audit

## Outcome

Queue-v99: three families, 13 cards, reviewed, gated and pushed. The run stopped at the
three-family cap.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-threshold-creatures | 4 | r1 CHANGES (2), r2 CHANGES (1, evidence), r3 **APPROVE**, r4 **APPROVE** after fixes | Pass |
| 02-sacrifice-damage-any-target | 5 | r1 CHANGES (1), r2 CHANGES (1, real), r3 **APPROVE** | same |
| 03-modal-damage-destroy-artifact | 4 | r1 CHANGES (3), r2 **APPROVE**, r4 **APPROVE** after fixes | same |

Cards: Nimble Mongoose, Seton's Scout, Werebear, Nantuko Calmer; Collateral Damage, Reckless Abandon,
Shrapnel Blast, Improvised Club, Artillerize; Molten Blast, Fiery Intervention, Ready to Rumble,
Tangletrap.

## What the completeness audit changed

The batch had already passed three review rounds and a full gate when the objective was re-read
requirement by requirement against disk. Three genuine gaps were found and fixed rather than reported
as done:

1. **Stale-target coverage was missing for families 01 and 03**, which the objective requires
   explicitly. Three scenario tests were added (matching the existing class for family 02), proven
   load-bearing by mutation, and reviewed in round 4.
2. **The `family.md` records did not carry the batch-gate summary** the objective requires by name.
   Each now records the gate id, status, covered families and commit/remote.
3. **`build/campaign/queue-v99/cards.tsv` did not exist.** The objective names it as part of live
   state. It is now generated from the pinned bulk.

`queue-exclusions.txt` was inspected and left unchanged: it is a frozen *pre-campaign* snapshot (4473
of 6032 registry cards are absent from it by design), the tooling filters against the live registry,
and all 77 prior runs worked the same way. Editing it would have been a false "fix".

## Review

Four rounds, each justified.

- **Round 1** found 6 blocking defects. Two were review-map spans the repository's own validator
  rejects (the only 4 of 3668 maps with that defect); one was a test that could not distinguish its
  cause (a priority refusal standing in for a shroud rejection); two were vacuous ruling claims.
- **Round 2** approved family 03 and found the Artillerize fix had **silently not applied** — an edit
  string stopped matching after `cargo fmt` reflowed the block.
- **Round 3** was the policy's exception, scoped to that genuine test-expectation defect, and approved.
- **Round 4** covered the newly added stale-target tests. It found the first draft's "no spillover"
  claim vacuous — the board had no second permanent to spill onto — and the fix added the witness the
  reviewer specified.

## Gate history, and why the last one is the authoritative one

Four full gates were run, each on the bytes that existed at the time:

| Gate | Result |
|---|---|
| `verify-9f3bbd30` | Pass, 12,221 tests — superseded (records edited afterwards) |
| `verify-05c7b359` | Pass, 12,224 tests — superseded (records edited afterwards) |
| `verify-96829eaa` | **Pass, 12,224 tests — authoritative** |

The r4 freeze was found to disagree with disk on four record entries because a gate identifier was
updated after freezing. The remedy was a re-freeze from disk plus a re-gate, not a revert.

**Final proof that the gate covers the delivered bytes.** The r5→r6 manifest diff showed **zero
product-byte changes** — only `family.md`, `status.tsv` and the review record moved — and the gate
exercised all three new tests by name.

The r6 check also exposed a structural flaw in the freeze itself: a record cannot cite the commit SHA
that contains it without changing after that commit, so a whole-manifest hash will always disagree
once the SHA is written down. `freeze.py` now records a separate **product digest** over the 36 files
the gate and reviewers judge, plus the 38 record files outside it. Manifest `r7`:
`4d63ac0c175cff09ce9334bf5bae93b86d5b0b6acdb419142229bcdaea208dc5`, product digest
`b9967e0cef9de506e73e39c5a8463ee54e9771a8b5a08e370ffdf2889a1b5e62`, verified 36/36 with zero
mismatches. That is the invariant a future run should check first.

## Delivery

Product commit `257b5754d`; remote `257b5754d5e69f50a6b36ecb4f6e08f6fc465a51` on
`origin/card-campaign`. A later record-only commit (`e888019220e883be0ce875a60d8902119aaaa511`)
records that SHA in `status.tsv` and the three `family.md` files. The authoritative check is that
`git rev-parse HEAD` equals `git rev-parse origin/card-campaign` after a fetch — at the end of run 99
both were `e88801922`. Further commits to this handoff move that SHA, which is expected.

Staged paths: the 13 card RONs, 13 review maps, six test files, the two test-registration modules, the
`move_permanent_to_graveyard` helper, `CARDS.md`, `oracle_fingerprints.tsv`, `cards.tsv`, and the
`build/campaign/families/q99-*/family.md` records (force-added, matching precedent since `build*` is
ignored). The queue directory stays ignored except `cards.tsv`.

## Evidence

- Gate `verify-96829eaa-f4ba-499f-a835-cbe397dbc9c5`: **Status Pass, ExitCode 0**, 12,224 tests,
  0 failed, 33 q99 instances including the three new stale-target tests.
- `scripts/check-card-evidence.ps1`: **PASS 3668 direct-RON review maps and their executable test
  references**.
- `build/campaign/queue-v99/review-rounds.md` holds all four rounds;
  `build/campaign/queue-v99/review/` holds manifests and snapshots r1–r6.
- `status.tsv` has three `verified` rows for queue-v99, each naming the batch and covering families.
- `blocked.tsv` is unchanged at 82 rows. No ID was retried; **no new blocker appeared** and no engine
  file was touched.

## Deviations

- **Crushing Vines was ejected** from family 03: its mode 1 is `Destroy`, not `DamageTarget`, and
  those differ on indestructible, regeneration, damage prevention and deathtouch, so the family's
  damage assertions could not honestly cover it. It is not blocked — it is the seed of a future
  `Destroy`-modal cohort.
- **A third and a fourth review round were opened**, each justified in `review-rounds.md`: round 3 for
  a defect that changed test expectations, round 4 for newly added test content.
- **`queue-exclusions.txt` was deliberately not edited**, per the analysis above.

## Next

Queue-v99 is exhausted and the cap is reached. Validated leads, none admitted:

- **`protection from <quality>`** (8 ready) — still only two name a colour/type `ProtectionQuality`
  can express. Six name a subtype or a colour count. A subtype leaf and a colour-count leaf would
  unlock six cards and remain the highest-value capability gap in this pool.
- **`Destroy`-modal** — Crushing Vines plus any other "choose one: destroy creature with flying /
  destroy artifact" cards, if 3+ exist.
- **`~ deals N damage to target creature` + surge** — `Boulder Salvo` still needs a cast-cost leaf.
- **`~ deals N damage to any target` + split second / buyback** — `Sudden Shock` and `Searing Touch`.
- **`cascade + haste`** and **`protection from artifacts`** remain clean two-card cohorts.

Blockers `#515`–`#540` stay excluded.

## Environment

Disk ran 15–17 GiB free against the gate's 10 GiB requirement. No `cargo clean` was needed and no
retention window was lost.

**Hash discrepancy carried forward for the fifth time:** the campaign brief states the pinned rulings
SHA-256 as `3ee07dbf…`. No file in the tree has that hash;
`build/campaign/source/rulings.jsonl.gz` hashes to `84f4c793…`, which its own `.meta.json` and every
queue script asserts. The brief forbids fetching or switching the pinned rulings, so the on-disk file
was used and its hash asserted.

## Tooling and lessons

- `build/campaign/queue-v99/analogue_cluster.py` — the scan to run first now that exact-shape grouping
  is exhausted.
- `build/campaign/queue-v99/profile.py` — proves the exact-shape well is dry.
- `build/campaign/queue-v99/freeze.py r1…r6` — manifest plus snapshot, one per round.
- **Two freeze/delivery drifts happened this run.** r2 lost an edit to `cargo fmt` reflow; r4 lost
  consistency because a record was edited after its bundle was frozen. The mitigations are now
  explicit: grep the file for the new text after any formatter run, and re-freeze (or prove a
  product-byte diff is empty) after any post-gate edit.
- **A vacuous test is the recurring review finding** across runs 96–99: an assertion that would still
  pass without the behaviour it claims to prove. The defence that worked is mutation — change the
  RON, confirm the intended test fails, restore.
