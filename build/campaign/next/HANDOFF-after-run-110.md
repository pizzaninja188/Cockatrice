# Handoff after run 110 (queue-v105 delivered)

## Result

Three ready families, twelve cards, delivered and pushed on `card-campaign`:

- Commit `32d7f046d` (cards, tests, maps, fingerprints, checklist); `origin/card-campaign` head is
  `32d7f046d92eba7f75c43d4d9333aaa513df0b99`, verified with `git ls-remote`.
- Batch gate: `verify-e0670cd1-5cc8-4110-bc7e-8bfce4c2ff4a` **PASS exit 0** (`-Side Rust -CardData`,
  one consolidated gate on the frozen r3 tree); all 47 q105 test lines green inside it (27 scenario +
  20 registry).
- Families: `q105-01-modal-restricted-destroy` (Crushing Canopy, Crushing Vines, Destroy Evil),
  `q105-02-colorless-land-riders` (Archaeological Dig, Blasted Landscape, Holdout Settlement,
  Survivors' Encampment), `q105-03-payload-then-draw` (Healing Hands, Recover, Leave in the Dust,
  True Love's Kiss, Urborg Uprising).
- `status.tsv` has three verified rows; twelve slugs added to `queue-exclusions.txt`.
- No engine, protobuf, relay or client file changed; `git diff` on `tricerules-core/src/` is empty.

## Review rounds

Round 1 was dispatched to three reviewers in one message. Family 01's reviewer failed twice at a
transport-level context-length error (never a content verdict). Families 02 and 03 returned blocking
findings:

- family 02: the missing-creature rejection test was vacuous (an empty cost selection is rejected
  before the candidate filter, so `.is_err()` passed with a legal creature present), and the
  2017-04-18 Desert ruling was attributed to a test that never read the subtype;
- family 03: Urborg Uprising's two pinned 2022-12-08 rulings were undispositioned, and the
  print-order test could not observe order through end state.

Round 2 (r2) re-dispatched family 01 for a first review and families 02/03 for deltas. Family 01
failed at transport level again; families 02 and 03 were **approved**. Round 3 (r3) reviewed family
01 in full on the final bundle: **approved**. Remaining findings were evidence-only — a stale canary
message and duplicate resolve, a mis-named regeneration test, a CR 609.3 attribution, a
dedicated-test count, a covers overclaim, and redundant fixture lines. All were fixed and recorded as
accepted evidence-only nits; no third content round was opened beyond the one file that needed a
first review.

Probes run this batch (each applied, observed red for the intended reason, restored byte-identically
with md5 compared): the tapped-creature and opposing-creature negatives in the land payment test
(making the announced creature legal flips them red), the Desert runtime type assertion (dropping the
subtype from the RON flips it red), and the Urborg all-targets-illegal no-draw test (leaving the
chosen target in place flips it red).

## State to resume from

- `card-campaign` == `origin/card-campaign` at `32d7f046d`; worktree clean after the evidence commit
  lands.
- Queue-v105 is exhausted. The next session expands queue-v106 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532 remain authoritative.
- Ready pool before this batch: 405 cards over 353 shapes. The v105 scans returned the same shape as
  v104: every exact-shape scan at 0 cohorts at 3+, one `protection from` group of 8 with only two
  nameable qualities, and 37 subset cores. Queue-v106 must again come from `subset_cohorts.py` cores
  or a new axis.
- Rejected cohorts worth remembering (recorded in `queue-v105/selection.md`): the 14-member bare
  `choose one` core is not a typed composition (mode shapes differ); the 15-member `draw a card.`
  core is a shared rider, not a composition; the 7-member `{t}: add {c}.` core includes three
  nonland mana-ability bodies and the selected family is the four Land members.
- Fingerprint refresh used the v105 batch refresh; the diff was twelve rows plus twelve checklist
  flips, no unrelated drift.
- Review bundle r1/r2/r3 manifests and snapshots are under `build/campaign/queue-v105/review/`. The
  r1 manifest is `a2f1a10f…` (product `9a99bf61…`), r2 `63d10100…` (`d9347353…`), and the final r3
  manifest is `abe6ada0…` (product `32c1fac2…`).
- `check-card-evidence.ps1` reports full-corpus PASS (3761 maps) on the final bytes.

## Notes

- **Disk recovery:** the gate first failed the environment preflight at 8.7 GiB free (10 GiB
  required). Removing `tricerules/target/debug/incremental` (22 GiB of disposable compiler cache)
  restored 30 GiB without touching any build artifact or source; the gate then passed. This is
  narrower than `cargo clean --profile dev`.
- The recurring brief hash line: `rulings.jsonl.gz` is `84f4c793…` on disk and in its own
  `.meta.json`; `3ee07dbf…` appears in no file. Eleventh recording.
- `build/campaign/tmp/redprobe-q105/` holds the pre-mutation copies used for the probes.
- Charts: Crushing Canopy and Crushing Vines differ only in mode 2 (enchantment vs artifact);
  Holdout Settlement and Survivors' Encampment print byte-identical second abilities and are kept as
  two definitions, with the registry test pinning both and the Desert subtype; Recover and Urborg
  Uprising print the same payload text apart from the count, and the registry test pins `(1,1)` vs
  `(0,2)`.
