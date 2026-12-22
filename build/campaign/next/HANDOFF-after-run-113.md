# Handoff after run 113 (queue-v108 delivered)

## Result

Three ready families, nine cards, delivered on `card-campaign`:

- `q108-01-cycling-two-spells` — Beneath the Sands, Floodwaters, Greater Sandwurm
- `q108-02-must-attack-creatures` — Deathbellow Raider, Impetuous Sunchaser, Kuldotha Ringleader
- `q108-03-indestructible-artifacts` — Darksteel Relic, Darksteel Gargoyle, Darksteel Sentinel

Product commit `26bf61d3e` on `origin/card-campaign`; remote SHA
`26bf61d3e4aa3d9eee321a813d6ebc8ba187db89`, verified with `git ls-remote`.

Batch gate `verify-6d92cb48-01d3-4902-88d8-1e461512ace2` **PASS exit 0**, one consolidated
queue-v108 run (`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`) on the
frozen final tree: verification environment, `git diff --check`, CardData, the card-data dependency
boundary, five package format checks, `cargo clippy --all-targets -D warnings`, and the full Rust
suite. **12,677 tests passed, 0 failed**, including all 26 `q108` tests by name. No engine, protobuf,
relay or client file changed.

## Queue-v108 selection

Expanded because queue-v107 was exhausted. Ready pool **370** (down 13 from v107's 383). The three
families came from `subset_cohorts.py` cores plus a fresh look at the keyword-line shape:

| Tool | Result |
|---|---|
| `fullset_scan.py` | still 1 exact-shape group at 3+ (`protection from`, 8 members, 6 unrepresentable) |
| `subset_cohorts.py` | 29 cores |
| `pair_cores.py` | 1 core (`enchant creature` + `+X/+X`, 4 members) |
| `profile.py` | 370 ready, 324 distinct shapes |
| `keyword_sets.py` | 0 exact-keyword-set cohorts at 3+ |

## Review rounds

Round 1 was dispatched to three reviewers in one message on the r1 bundle (SHA-256 `6efb9abd…`).
**All three returned "changes required"**, and every finding was substantive:

- family 01: the Greater Sandwurm ruling fixture said "grows" but shrank, with no rules-level power
  change; "basic land" was never asserted (a `Land` filter would have passed); a false red-log
  citation; a `contains("target")`-style masking risk in the outside-the-hand test; a vacuous
  `!contains(Convoke)` assertion.
- family 02: the family record claimed the runtime `must_attack_if_able` flag is only populated on
  the dev-move path — **false**, it is seeded at object construction — so the cast-path runtime
  characteristic was untested.
- family 03: the Sentinel "vigilance" test never declared an attack, so it would pass for any
  permanent; and the cited red log was a malformed CLI invocation.

Round 2 (delta, SHA-256 `b0e76f72…`) returned **approved** for family 02 and **changes required** for
01 and 03. Both round-2 findings were machine-checked and real: the test renames in the round-1 fixes
left `review-maps/greater_sandwurm.json` and `review-maps/darksteel_sentinel.json` citing test names
that no longer existed, which `scripts/check-card-evidence.ps1` rejects. Both maps were corrected, the
RON comment's "pumps the blocker above the bound" wording was fixed, and CardData Check was re-run
(`card-data-61c245ce-…`) to prove the corrected maps resolve.

No third round was needed: the remaining round-2 items were evidence wording and a dead local
variable, both accepted as nits and fixed without another review.

## Probes run

Each applied, observed, failed for the intended reason, restored byte-identically with md5 compared:

- Greater Sandwurm `AtMost(2) → AtMost(0)` → the power-2 blocker is wrongly accepted.
- Beneath the Sands `BasicLand → Land` → the nonbasic land is wrongly offered.
- Darksteel Sentinel `[Flash, Vigilance, Indestructible] → [Flash, Indestructible]` → the vigilance
  attack scenario fails at `CR 702.20b`.
- Kuldotha Ringleader battle cry `+1/+0 → +2/+0` → the ally ends at power 4.
- Deathbellow Raider regenerate `{2}{B} → {1}{B}` → the exact-cost assertion fails.

## Intended red

Rerun per family on the final test files with the RONs absent, because round 1 correctly rejected the
original citations:

- family 01: `20261207-203636-100` — 6 of 7 fail (the cost-rejection test passes in the red state by
  construction, recorded honestly).
- family 02: `20261207-203726-086` — all 6 fail with `MissingCard`.
- family 03: `20261207-203845-014` — all 6 fail with `MissingCard`.

## Corrections made during authoring (carry forward)

1. **Golden Egg and Spare Supplies never printed Indestructible.** The first family-03 draft grouped
   them as "cheap artifacts"; the focused green test caught it, both were dropped, and the family was
   rebuilt around the real keyword-line shape. `selection.md` now records that redefinition.
2. **`must_attack_if_able` is seeded by `new_object_from_card`**, not by the dev-move path. Cast the
   **deck-constructed** copy (`ensure_card_in_hand`) to assert the runtime flag; `inject_card_into_hand`
   builds a `GameObject` with the flag hardcoded false.
3. **Renaming a test requires updating every review map that cites it.** Two dangling references
   survived a round because the renames were only applied to the test files. CardData Check catches
   this; run it after any test rename.
4. **`cargo clippy --quiet` writes a zero-byte log on success**, which is useless as `-D warnings`
   evidence. Drop `--quiet` to capture the `Finished` line.
5. `run-quiet-command.ps1` needs `pwsh -NoProfile -Command` with an `@(...)` argument array; passing
   comma-joined args from bash produces a bogus `cargo` subcommand.

## State to resume from

- Queue-v108 is exhausted. The next session expands queue-v109 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532, #540 remain authoritative.
- Ready pool roughly 361 cards after this batch.
- Deferred cohorts worth revisiting (recorded in `queue-v108/selection.md`):
  `enchant creature` + `+X/+X` (4 members, three distinct rider shapes), the remaining
  `cycling {2}` spells (Drifting Djinn, Lay Claim, Marshaling Cry — each needs a program, a
  control-change Aura, or a third clause), and Arcum's Astrolabe's `{S}`-on-a-nonland-artifact
  presentation question.
- `protection from <quality>` remains the top capability ask, unchanged since v99.
- Fingerprint refresh produced exactly 9 new rows and 9 checklist flips, no unrelated drift.

## Recurring brief hash line

`rulings.jsonl.gz` is `84f4c793…` on disk and in its own `.meta.json`; `3ee07dbf…` appears in no
file. Fourteenth recording.
