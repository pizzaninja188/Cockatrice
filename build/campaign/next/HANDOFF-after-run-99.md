# Handoff after run 99 — three families reviewed, gated and pushed

## Outcome

Queue-v99: three families, 13 cards, one consolidated full gate on the final bytes. This reaches the
session's three-family cap, so the run stops there.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-threshold-creatures | 4 | r1 CHANGES (2), r2 CHANGES (1, evidence-only), r3 **APPROVE** | Pass |
| 02-sacrifice-damage-any-target | 5 | r1 CHANGES (1), r2 CHANGES (1, real), r3 **APPROVE** | same |
| 03-modal-damage-destroy-artifact | 4 | r1 CHANGES (3), r2 **APPROVE** | same |

Cards: Nimble Mongoose, Seton's Scout, Werebear, Nantuko Calmer; Collateral Damage, Reckless Abandon,
Shrapnel Blast, Improvised Club, Artillerize; Molten Blast, Fiery Intervention, Ready to Rumble,
Tangletrap.

## Queue expansion

Queue-v98 was fully delivered, so `build/campaign/queue-v99/` was created. **All four v98 scans now
return zero cohorts at 3+** on this tree, and `fullset_scan` keeps exactly one group at 3+ — the
untyped `protection from` cohort. `profile.py` explains why: the 468 ready cards occupy 404 distinct
clause-shape sets, 352 of them singletons.

The new axis is `analogue_cluster.py`: group every ready card by its **closest shipped analogue**
(Jaccard ≥ 0.5 on the normalized clause-shape set), then adjudicate the 25 resulting clusters. The
three selected are the ones whose members genuinely share one stable typed shape and differ only in
parameters — which is the band definition ("group by stable typed shape, not only normalized Oracle
text"), not a relaxation of it.

The two cross-checks matter: `param_payload.py` independently reproduced the same pool from a
different direction, and the analogue table's every entry names a shipped card that carries the
destination.

## Review

Three rounds for the batch, one of them the policy's exception.

- **Round 1** found 6 blocking defects. Two were **review-map spans that the repository's own
  validator rejects** (all four family-03 maps covered printed line 2 twice, and were the only 4 of
  3668 maps in the tree with overlapping spans). One was a **test that could not distinguish its
  cause**: the shroud rejection was actually a priority refusal, and would have passed with Shroud
  deleted. Two were vacuous ruling claims, one an unasserted ruling.
- **Round 2** approved family 03 outright and found that the Artillerize fix had **silently not
  applied** — an earlier edit was lost when `cargo fmt` reflowed the surrounding code. That is a
  test-content defect, which is the only thing the policy allows a third round for.
- **Round 3** was scoped to the Artillerize expectation plus the accepted corrections, and approved
  with no blocking findings.

### Lesson

The lost edit is the important one. I had applied it with a string replacement that matched the
pre-`cargo fmt` formatting; `cargo fmt` had already reflowed the block, so the replacement silently
did nothing and I did not re-read the file. **A "fixed" claim must be verified by re-reading the
actual bytes after every intervening formatter run**, not by trusting that the replacement applied.
Every later fix in this run was confirmed by grepping the file for the new text.

## Delivery

Product commit `be0fc60f0`; the product-bytes remote was
`be0fc60f0d0895a11e8835f2c3042f5fe1f0a802` on `origin/card-campaign`, verified by `git fetch` +
`git rev-parse`. One evidence-only commit follows it (`bccc11394`, recording `status.tsv` and this
handoff); later commits touch this handoff alone. The authoritative check is that
`git rev-parse HEAD` equals `git rev-parse origin/card-campaign` after a fetch — at the end of run 99
both were `bccc113941b4a2e998f7855a93ff17d255988756`. A later commit to this file moves that SHA,
which is expected. Staged paths were the 13 card RONs, 13 review maps, six test files, the two test-registration
modules, the one test-helper `Copy` derive, `CARDS.md`, `oracle_fingerprints.tsv` and the three
`build/campaign/families/q99-*/family.md` records (force-added, matching precedent since `build*` is
ignored); the queue directory stays ignored.

### Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran once for the whole batch on the final bytes: gate
`verify-9f3bbd30-0e9a-4487-af25-bc8781aeffeb`, **Status Pass, ExitCode 0**. Environment,
`git diff --check`, CardData, the card-data dependency boundary, five package format checks,
`cargo clippy --all-targets -- -D warnings` and the full Rust suite. **12,221 tests passed, 0 failed**,
including 30 q99 instances.

`scripts/check-card-evidence.ps1` also passed: **3668 direct-RON review maps and their executable
test references**.

## Evidence

Retained logs under `build/verification-logs/`: the gate directory above, four `card-data-*`
preparation runs and four `card-evidence-*` runs.
`build/campaign/queue-v99/review-rounds.md` holds the full adjudication record, `review/` the three
manifests (r1, r2, r3) and their snapshots.

Two refreshes were executed, one per family increment; the second reported only the 13 new
fingerprint rows and the 13 `CARDS.md` flips, no unrelated drift.

## Deviations and judgement calls

- **Crushing Vines was ejected** from family 03. Its mode 1 is `Destroy`, not `DamageTarget`, and
  those differ on indestructible, regeneration, damage prevention and deathtouch, so a family whose
  tests assert "mode 1 deals N damage" cannot honestly cover it. The coherent remainder is four
  cards, inside the 3–5 band. It is **not** blocked — it is a candidate for a future
  `Destroy`-modal cohort.
- **A third review round was opened**, justified in `review-rounds.md`: round 2 proved a round-1
  blocking defect was a genuine missing test expectation rather than an evidence-only problem. No
  reviewer requested a fourth round.
- **Family 03's `Destroy` mode is described as `subject`**, not `target`: the field is
  `EffectSubject`.

## Next

Queue-v99 is exhausted and the session has reached its three-family cap. Validated leads, **none
admitted to a family**:

- **`protection from <quality>`** (8 ready) — still only two name a colour/type `ProtectionQuality`
  can express. Six name a **subtype** (`Spirits`, `Vampires`, `Elves`, `Kavu`, `Goblins`) or a colour
  count (`multicolored`, `monocolored`). A subtype leaf and a colour-count leaf on
  `ProtectionQuality` would unlock six cards and remains the single highest-value capability gap in
  this pool.
- **`Destroy`-modal** — Crushing Vines plus the other "choose one: destroy creature with flying /
  destroy artifact" cards is a real cohort if one exists at 3+. Worth a scan; the family-03 ejection
  is the seed.
- **`~ deals N damage to target creature` + surge** — `Boulder Salvo` still needs a cast-cost leaf.
- **`~ deals N damage to any target` + split second / buyback** — `Sudden Shock` and `Searing Touch`
  still need cast-time keyword destinations.
- **`cascade + haste`** (Bloodbraid Elf, Boarding Party) and **`protection from artifacts`**
  (Needlebug, Tel-Jilad Archers) remain clean two-card cohorts, below the three-card floor.
- **`haste + myriad`** (Tiamat's Fanatics, Warchief Giant) — two cards, and `myriad`'s destination
  still needs checking.

Blockers `#515`–`#540` stay excluded. No row was retried; **no new blocker appeared** — no engine
file was touched, so there was nothing to file.

## Environment

Disk started the run at 17 GiB free; the gate ran at 15 GiB, above its 10 GiB requirement. No
`cargo clean` was needed. Pre-Nov-28 verification logs remain pruned from the previous run, so
nothing inside the retention window was lost.

**Hash discrepancy carried forward for the fifth time:** the campaign brief states the pinned rulings
SHA-256 as `3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz`
hashes to `84f4c793…`, which is what its own `.meta.json` and every queue script asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file was used and its hash asserted.
Worth resolving in the brief.

## Reusable tooling from this run

- `build/campaign/queue-v99/analogue_cluster.py` — the scan to run first now that exact-shape
  grouping is exhausted. It finds families by closest shipped analogue and prints each member's
  Oracle text next to its score.
- `build/campaign/queue-v99/profile.py` — the diagnostic that proves the exact-shape well is dry
  (group-size histogram and all remaining singletons/pairs).
- `build/campaign/queue-v99/freeze.py r1|r2|r3` — manifest plus snapshot. Each round gets its own
  bytes, so a fix never destroys what a reviewer read.
- **The lesson**: after any formatter run, re-read the file to confirm the edit landed. A silent
  no-op replacement is invisible unless you grep for the new text.
