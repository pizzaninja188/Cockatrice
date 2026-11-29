# Handoff after run 96 — three families reviewed, gated and pushed

## Outcome

Queue-v96 batch A: three families, 15 cards, one consolidated full gate on the final bytes. This
reaches the session's three-family cap.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-affinity-parameter-extension | 8 | r1 CHANGES REQUIRED (3 blocking), r2 CHANGES REQUIRED (2 blocking, one a real test defect) | Pass |
| 02-changeling-keyword | 4 | r1 **APPROVE**, r2 **APPROVE** | same |
| 03-cycling-keyword | 3 | r1 CHANGES REQUIRED (3 blocking), r2 CHANGES REQUIRED (2, both in the family record) | same |

Cards: Spire Golem, Angelic Observer, Sky-Blessed Samurai, Argivian Phalanx, Oxidda Finisher,
Hellspur Brute, Leonardo Worldly Warrior, Ethersworn Sphinx; Avian Changeling, Changeling Sentinel,
Game-Trail Changeling, Venomous Changeling; Jungle Weaver, Shimmering Barrier, Striped Riverwinder.

## Queue expansion

Queue-v95 was fully delivered, so `build/campaign/queue-v96/` was created. Three scans were run:
`cohort_scan.py` (v95's clause-gated scan, unchanged), plus two new groupings.

- `tools/kw_only.py` — cards whose entire text is keyword lines. Found exactly one group at 2+
  (`cascade + haste`: Bloodbraid Elf, Boarding Party). Below the three-card floor; held.
- `tools/one_clause.py` — cards with exactly one non-keyword clause, grouped on that clause. 44 groups
  at 2+, 6 at 3+. **This is the scan to reuse for the simple family band**: it isolates one-primitive
  cards, which are the lowest-risk members.

The methodological finding: **the affinity shape is now the richest in the pool.** v95's handoff named
three more authorable affinity cards; this scan found **eight**, not three, and each covers a distinct
*kind* of predicate: a land subtype, a creature subtype, an artifact subtype, the unfiltered creature
predicate, a permanent type, and the five-branch outlaw disjunction. That is why family 01 is eight
cards rather than a fabricated ten.

## What this run had to solve

Every round-1 blocking finding was a defect in the **evidence**, not the card data, and the round-2
review found that two of the fixes had themselves introduced defects. In order:

1. **A vacuous cascade assertion.** `stack.len() > 1` proves only that the cast pushed something. Fixed
   to find the item by `ability_text == Some("Cascade")`, assert its `source_permanent_id`, and assert
   the effect payload `[SpellEffectKind::Cascade { source_mana_value: 9 }]` — 9 being the printed mana
   value rather than the 7 paid. That payload is what proves the reduction never reached the mana value.

2. **A vacuous attack-legality assertion.** `selectable_attacker_ids` is only populated during
   `DeclareAttackers`, so reading it in the precombat main is empty for every creature; the freshly cast
   Barrier was also summoning sick. A vanilla 4/4 would have passed. Fixed with the shipped
   `q33_keyword_only_remnants_batch.rs` idiom plus a decoy legal attacker, so the test now asserts the
   decoy *is* selectable and the Barrier is not.

3. **Three cards whose "counts only its own class" claim was not behavioural.** Angelic Observer
   (Citizen), Sky-Blessed Samurai (Enchantment) and Ethersworn Sphinx (Artifact) each had a decoy that a
   *widened* predicate would also count, so `Citizen → any creature` or `Artifact → Equipment` would
   still have passed. Fixed by giving each card a widened-class *and* a displaced-class decoy; the
   mutations now fail with `6 vs 2` and `2 vs 4`.

4. **The round-2 follow-up caught my own fix.** The replacement predicate test derived `"outlaw-or"`
   from a test-table flag before touching the filter, so Hellspur Brute's authored disjunction was never
   read. That is the same defect class as the finding it was meant to fix. Corrected to read
   `filter.any_of` and format the branch subtypes; proven falsifiable by swapping one branch.

5. **Two comments asserted evidence that did not exist.** `argivian_phalanx.ron` and
   `leonardo,_worldly_warrior.ron` attributed a `mana_value` assertion to a shared scenario that never
   read it, and the fix for the first introduced a `{5}{W}` claim where the scenario pays `{3}{W}`. Both
   were rewritten against the actual test bodies.

6. **Two wrong CR numbers, both corpus-wide habits.** Hexproof was cited as 702.18 (that is shroud;
   hexproof is 702.11) — the same swap exists in `tricerules-card-model/src/primitives/keywords.rs`, which
   is where I most likely absorbed it. And 601.2f was glossed as "the reduction applies while the spell
   is on the stack"; 601.2f is total-cost determination and the reduction is 702.41a. Both corrected
   here; the engine comment is pre-existing and out of scope.

**One process failure of my own, recorded rather than hidden:** I added `snapshot-r{n}.tar` specifically
so reviewed bytes would survive a fix, then re-ran `freeze.py r2` after applying the fixes and overwrote
the round-2 snapshot. The round-2 digests survive because both reviewers recomputed and reported them,
but the round-2 bytes cannot be re-hashed. The mitigation is mechanical, not rhetorical: comparing every
batch RON in `snapshot-r1.tar` against the delivered bytes with comment lines stripped shows **zero**
semantic bodies changed across both rounds. Full detail in `review-rounds.md`.

## Review

Two independent read-only rounds, two reviewers per round (families 02 and 03 combined in round 2
because 02 had no blocking findings). Round 3 was not opened: every round-2 finding was either a
citation, wording or attribution problem, or a test-expectation defect that was then verified by
mutation against the real card data.

- Round 1: `manifest-r1.json` SHA-256 `e46a5684…`, `snapshot-r1.tar` `dbcbaf94…`, 76 entries. Verdicts:
  01 CHANGES REQUIRED (3), 02 APPROVE, 03 CHANGES REQUIRED (3).
- Round 2: reviewed manifest `88179c99…`, reviewed snapshot `62fc8dae…`, 76 entries. Verdicts:
  01 CHANGES REQUIRED (2), 02 **APPROVE**, 03 CHANGES REQUIRED (2).
- Final bytes: `manifest-r3.json`, digest in `review/r3-digest.txt`, 77 entries.

Every reviewer independently recomputed the manifest digest and every entry hash and byte count, and
confirmed the tar members match.

## Delivery

Product commit `ac74850c8`; remote `ac74850c8d284b6585a076ce19c20ddf0befbe80` on `origin/card-campaign`,
verified by `git fetch` + `git rev-parse`. Staged paths were the fifteen card RONs, fifteen review maps,
the two new test files, the two test-registration files, `CARDS.md`, `oracle_fingerprints.tsv` and the
three tracked `build/campaign/families/q96-*/family.md` records; the queue directory stays ignored,
matching the v88–v95 precedent.

### Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData` with the campaign
`cards-validation.xml`) ran once for the whole batch on the final bytes: gate
`verify-e252ce2a-4890-4388-b6aa-a64805dfc73f`, **Status Pass, ExitCode 0**. Environment, `git diff
--check`, CardData, the card-data dependency boundary, five package format checks, `cargo clippy
--all-targets -- -D warnings` and the full Rust suite. 28 q96 test instances observed, zero failures.

## Evidence

Retained logs under `build/verification-logs/`: the gate directory above plus the
`card-evidence-*` and `card-data-*` preparation runs. `build/campaign/queue-v96/gate.log` holds the
gate transcript, `review-rounds.md` the review record, `review/` the three manifests and snapshots.

One refresh executed, before the final gate: 15 fingerprint rows added, 15 `CARDS.md` flips, no
unrelated drift. A second refresh after the round-2 fixes reported no change, confirming the fixes were
comment- and test-only for card data.

## Next

Queue-v96 is exhausted and the session has reached its three-family cap. Validated leads, **none
admitted to a family**:

- **Affinity is now genuinely exhausted** for authorable members. Nine pool cards remain and every one
  needs untyped support: Dross Golem (Fear), Vestige of Emrakul (devoid), Borg Cube (Spacecraft/Station
  frame), "affinity for historic" (a disjunction the model cannot name), affinity for outlaws (taken),
  and Towns/Daleks/Vulcans (not matcher-visible creature types). Panther Robot and Thought Monitor are
  authorable but duplicate the artifacts parameter already covered three times.
- **`cascade + haste`** (Bloodbraid Elf, Boarding Party) is typed on both sides and is a legitimate
  two-card cohort, but two is below the simple-cohort floor. If the brief ever admits two-card cohorts,
  this is the cleanest one in the pool.
- **`protection from artifacts`** (Needlebug, Tel-Jilad Archers) is authorable —
  `ProtectionCardType::Artifact` exists — and is also a two-card cohort. The eight-card
  `protection from <subtype>` family remains blocked because `ProtectionQuality` has no subtype leaf.
- **`cycling` + keyword** has more members than the three taken (Striped Riverwinder was the only
  colored-cost creature; `desert_cerodon` and `lurching_rotbeast` already ship). A four-to-six card
  extension is available if the queue wants it.
- **`eternalize`** (3) still has no general typed contract: Fanatic of Rhonas reaches it through a
  hard-coded token from a graveyard activation, so each card would need its own token. Not a stable
  shape.
- Blockers `#515`–`#540` stay excluded. No row was retried; no new blocker appeared.

## Reusable tooling from this run

- `build/campaign/queue-v96/tools/one_clause.py` — **use this to find simple-band families**; it
  isolates one-payload cards and found the affinity extension that the clause-cohort scan did not rank.
- `build/campaign/queue-v96/freeze.py r1|r2|r3` — writes a manifest *and* a tar snapshot. **Freeze a new
  round name after fixes; never re-run an earlier round**, or the reviewed bytes are lost.
- `build/campaign/queue-v96/review-rounds.md` — the pattern for recording adjudications, mutation
  results and accepted nits.
- The mutation technique: for every consequential assertion, make the smallest change to the *card data*
  that should break it and confirm the failure. It caught two assertions that a green suite could not
  distinguish from vacuous, and it is the only reason I trust the round-1 fixes.

## Environment

`cargo clean --profile dev` remains the disk recovery. The gate prunes build evidence older than 14 days
by default, so do not read a missing old log as lost delivery evidence.

**Hash discrepancy carried forward:** the campaign brief states the pinned rulings SHA-256 as
`3ee07dbf…`. No file in the tree has that hash; the file at `build/campaign/source/rulings.jsonl.gz`
hashes to `84f4c793…`, which is also what its own `.meta.json` and queue-v95's `prepare.py` assert.
Because the brief forbids fetching or switching the pinned rulings, the on-disk file was used and its
hash asserted. Worth resolving in the brief before the next run.
