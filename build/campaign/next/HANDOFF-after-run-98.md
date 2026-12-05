# Handoff after run 98 — three families reviewed, gated and pushed

## Outcome

Queue-v98: three families, 9 cards, one consolidated full gate on the final bytes. This reaches the
session's three-family cap.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-any-target-damage-riders | 3 | r1 CHANGES REQUIRED (4), r2 **APPROVE** | Pass |
| 02-target-creature-damage-riders | 3 | r1 CHANGES REQUIRED (4), r2 **APPROVE** | same |
| 03-flying-haste-riders | 3 | r1 CHANGES REQUIRED (5), r2 **APPROVE** | same |

Cards: Puncture Blast, Reality Hemorrhage, Stoke the Flames; Alchemist's Greeting, Bituminous Blast,
Marvelous Melee; Kitchen Imp, Shivan Branch-Burner, Stormchaser Mage.

## Queue expansion

Queue-v97 was fully delivered, so `build/campaign/queue-v98/` was created. Four scans were written
under `queue-v98/tools/`, and two of the results are the useful ones:

- `core_rider.py` is the scan that matters. v97's `shape_family.py` required every member of a cohort
  to print the **same set** of keywords, which is wrong for a rider family: `Flying, Haste`+madness
  and `Flying, Haste`+prowess are still one family, because a rider is an independent typed entry.
  Grouping on core shapes alone and then admitting only members whose *every* rider has a shipped
  typed destination produced exactly three cohorts.
- `param_payload.py` independently reproduced all three from a different direction (single payload
  line, integers masked), which is the cross-check that makes the selection defensible.
- `multi_clause.py` and `keyword_pairs.py` were the negative controls: **0** 2–3-clause cohorts at 3+,
  and 8 pure-keyword cohorts that are all exactly **2** cards.

## The one semantic question settled before selection

v97's handoff flagged `Wither` on a spell as undecided and held the cohort. It is settled from the
code and now shipped:

- `resolution/mod.rs::resolving_source_has_keyword` returns
  `definition.face(top.face_index).keywords.contains(&keyword)` when `source_permanent_id` is `None`,
  which is how a spell is built at `casting.rs:2011`.
- `damage.rs:496` sets `spec.event.source.wither` from that call; `damage.rs:2155` suppresses marked
  damage; `damage.rs:568` stages the counters.

Removing `keywords: [Wither]` makes the canary observe 3 marked damage and 0 counters, so the path is
real and load-bearing, not incidental.

## Review

Two rounds, no third.

Round 1 found 13 blocking defects across the three families. The most serious was in family 02:
`alchemists_greeting.ron` mapped the madness static to `OracleLines([1])`, the **damage** line, and
the review map mirrored the inversion, so a client would have rendered the damage text as the madness
ability. Every other shipped madness card uses line 2.

The recurring class was **vacuous "exercised" ruling claims** — a ruling marked EXERCISED whose cited
test would still pass with the clause removed. Seven were found and each is now either genuinely
exercised by a new assertion or honestly relabelled NOT EXERCISED. Two of them became real tests:

- `q98_any_target_damage_stoke_the_flames_convokes_a_summoning_sick_creature` — sets the flag
  explicitly; convoking is still legal, which is the representable proxy for "continuous control".
- `q98_any_target_damage_stoke_the_flames_convokes_a_blocker_in_combat` — the **defender** casts in
  their declare-blockers step and convokes their own blocker, then asserts the block survives.

Round 2 approved all three families and no reviewer requested a round 3. Ten accepted nits were then
fixed without further review, per policy, and each was verified by grepping the artifact.

### The lesson carried forward from v97, applied

Every "fixed" claim was checked by grepping the frozen artifact for the new text, not by re-reading
intent. Two claims still turned out to be overstated in the family records (the CR citation changes
and which precedent `issue_145_convoke.rs` provides); the round-2 reviewers caught both, and both
records were corrected. **The mitigation is not enough on its own: grep the artifact AND read what
the grep means.** The specific trap was asserting a citation had been *changed* when only a new
instance had been *added* elsewhere.

## Delivery

Product commit `150239f72`; remote `150239f72a7ae5ee9dfd95056d3d0f059ec3563e` on
`origin/card-campaign`, verified by `git fetch` + `git rev-parse`. Two evidence-only commits
follow it: `206bd1a40` records `status.tsv` and this handoff, and later commits touch this handoff
alone. The authoritative check is that `git rev-parse HEAD` equals
`git rev-parse origin/card-campaign` after a fetch; at the end of run 98 both were
`99cde735fd26c0856b201ca5febff84547a5d02d`. A later commit to this file moves that SHA, which is
expected. Staged paths were the nine card
RONs, nine review maps, six test files, the two test-registration modules, `CARDS.md`,
`oracle_fingerprints.tsv` and the three tracked `build/campaign/families/q98-*/family.md` records
(force-added, matching the v88–v97 precedent since `build*` is ignored); the queue directory stays
ignored.

### Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran once for the whole batch on the final bytes: gate
`verify-e28591d2-b2a6-4c97-85c2-09cd4d649a02`, **Status Pass, ExitCode 0**. Environment,
`git diff --check`, CardData, the card-data dependency boundary, five package format checks,
`cargo clippy --all-targets -- -D warnings` and the full Rust suite. **12,191 tests passed, 0
failed**, including 29 q98 scenario instances and 9 registry instances.

## Evidence

Retained logs under `build/verification-logs/`: the gate directory above plus three `card-data-*`
preparation runs. `build/campaign/queue-v98/review-rounds.md` holds the full adjudication record,
`review/` the three manifests (r1, r2, r3) and their snapshots.

Three refreshes were executed, one per family increment; the last reported only the nine new
fingerprint rows and the nine `CARDS.md` flips, no unrelated drift.

## Next

Queue-v98 is exhausted and the session has reached its three-family cap. Validated leads, **none
admitted to a family**:

- **`protection from <quality>`** (8 ready) — only two name a quality `ProtectionQuality` can express
  (`Color`/`CardType`). The other six name a **subtype** (`Spirits`, `Vampires`, `Elves`, `Kavu`,
  `Goblins`) or a colour count (`multicolored`, `monocolored`). That is a genuine capability gap:
  a subtype leaf and a colour-count leaf on `ProtectionQuality`. It would unlock six cards and is the
  single highest-value engine capability left in this pool.
- **`~ deals N damage to target creature` + surge** — `Boulder Salvo` is a fourth member but `surge`
  has no typed destination. One small cast-cost leaf would make it a four-card family.
- **`~ deals N damage to any target` + split second / buyback** — `Sudden Shock` and `Searing Touch`
  are the two blockers; both are cast-time keywords with no typed destination.
- **`cascade + haste`** (Bloodbraid Elf, Boarding Party) and **`protection from artifacts`**
  (Needlebug, Tel-Jilad Archers) remain clean two-card cohorts, below the three-card floor.
- **`haste + myriad`** (Tiamat's Fanatics, Warchief Giant) — two cards; `myriad` has only a
  landscape card in the registry, so the trigger would need checking before claiming it is typed.
- **Lenient wildcard recovery** (flagged by the r1 reviewer, not acted on): `crate::pump_self_cohort`
  and similar modules are inaccessible from other test modules, so `rustc` reports suggestions for
  every same-named private helper. It is noise, not a defect.

Blockers `#515`–`#540` stay excluded. No row was retried; **no new blocker appeared** — no engine
file was touched, so there was nothing to file.

## Environment

Disk reached 14 GiB free against the gate's 10 GiB requirement. Rather than `cargo clean` (which the
v97 handoff needed and which costs a full rebuild), pre-Nov-28 verification logs were pruned: the gate
already prunes older than 14 days by default, so nothing in the retention window was lost. The run
proceeded at 20 GiB free. **This is the cheaper recovery and should be tried before `cargo clean`.**

**Hash discrepancy carried forward for the fourth time:** the campaign brief states the pinned rulings
SHA-256 as `3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz`
hashes to `84f4c793…`, which is what its own `.meta.json` and every queue script asserts. The brief
forbids fetching or switching the pinned rulings, so the on-disk file was used and its hash asserted.
Worth resolving in the brief.

## Reusable tooling from this run

- `build/campaign/queue-v98/tools/core_rider.py` — the rider-family scan. Run it first; the
  `UNTYPED RIDERS BLOCKING MEMBERS` ledger at the bottom is the capability backlog in priority order.
- `build/campaign/queue-v98/tools/param_payload.py` — the independent cross-check.
- `build/campaign/queue-v98/freeze.py r1|r2|r3` — manifest plus tar snapshot. Note `SHARED_PATHS`
  must list every test file including the cards-side one; omitting it was a round-1 blocking finding.
- **The lesson**: when fixing an evidence claim, grep the artifact for the new text **and** re-read
  whether the claim is about a change or an addition. Two "fixed" claims were still wrong after a
  grep that found a matching string elsewhere in the file.
