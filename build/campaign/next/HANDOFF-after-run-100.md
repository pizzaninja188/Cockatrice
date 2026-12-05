# Handoff after run 100 — three families delivered, queue-v100 opened

## Outcome

Queue-v99 was fully delivered, so this run expanded a new queue (`queue-v100`) and delivered three
families, 11 cards, reviewed, gated and pushed. The run stopped at the three-family cap.

| Family | Cards | Review | Gate |
|---|---:|---|---|
| 01-convoke-spells | 5 | r1 CHANGES (1), **r2 APPROVE** | Pass |
| 02-tutor-sorceries | 3 | r1 CHANGES (2), **r2 APPROVE** | same |
| 03-destroy-creature-or-planeswalker | 3 | r1 CHANGES (1), **r2 APPROVE** | same |

Cards: Meeting of Minds, Mob, Meditation Puzzle, Pause for Reflection, Sundering Vitae; Diabolic
Tutor, Razaketh's Rite, Diabolic Intent; Powerstone Fracture, Annihilating Glare, Spark Harvest.

## How the queue was found

Every exact-shape scan from v99 was re-run unchanged and is still dry for cohorts at 3+
(`fullset` 1 group, `core_rider` 0, `multi_clause` 0, `param_payload` 0, `keyword_pairs` 8 pairs all
of size 2). A new scan, `subset_cohorts.py`, takes every clause shape carried by 3+ ready cards,
intersects their shape sets, and keeps members adding at most two lines. That is the campaign's own
family definition and it finds 54 cores, of which three were clean enough to admit.

The three selected families are not fragments of colour cycles: each is one stable typed entry plus
independent typed riders, and family 03 deliberately keeps both printed orders of the same
mana/sacrifice pair, which a normalized-text grouping would have collapsed.

## What the reviews actually caught

Round 1 found one genuine defect per family, and all three were the same class the previous four runs
kept finding — **an assertion that could not distinguish its own cause**:

1. The convoke-colour test supplied only three units against a four-symbol cost, so "not enough
   mana" and "generic cannot pay a pip" were indistinguishable. Fixed by supplying exactly four
   units (the printed symbol count) so the pip is the only unsatisfied demand.
2. The canary's shuffle was claimed three ways but never asserted, and the chosen card was seeded on
   top, so "take the top card" would have passed. Fixed by seeding the chosen card at the **bottom**
   behind a decoy, and by asserting exactly one shuffle.
3. The planeswalker leg of every "destroy creature or planeswalker" test was **vacuous**: the fixture
   injects a walker without the entry replacement that materializes printed loyalty, so CR 704.5i
   binned it before the assertion. The spell could have been Divination and the test would pass.
   Fixed by setting printed loyalty and asserting that counter value before the cast. This was
   proven load-bearing: mutating the payload to creature-only now fails with "target must be a
   creature on the battlefield".

Round 2 approved all three. Its remaining items were evidence, wording and attribution only, so per
the campaign contract they were accepted as nits, fixed, and recorded in `review-rounds.md` — **no
third round was opened**.

## Gate

One consolidated gate on the final bytes: `verify-67ad8cf3-4d39-444a-aeca-78286cb0ca17`,
**Status Pass, ExitCode 0**, **12,252 tests, 0 failed**, all 28 `q100_*` tests present by name.
`scripts/check-card-evidence.ps1` PASS with **3679** direct-RON maps.

A post-gate record edit was checked the way run 99 taught: the r2→r3 manifest diff shows exactly
three product changes (the nits applied after the delta review), and all three files' mtimes precede
the gate log's, so the gate covers the delivered bytes. No further product change happened after the
gate.

## Delivery

Product commit `d34e32ff28d7672bc4371cd031edd980c3582f3c`; remote
`d34e32ff28d7672bc4371cd031edd980c3582f3c` on `origin/card-campaign`, verified by `git fetch` +
`git rev-parse`. The record-only commit that follows this handoff moves the branch head again, which
is expected; the authoritative check is `git rev-parse HEAD == git rev-parse origin/card-campaign`
after a fetch.

Staged paths: 11 card RONs, 11 review maps, six test files, the two test-registration modules, the
11 fingerprint rows, `CARDS.md`, `cards.tsv`/`revalidation.tsv`, the queue's scripts and brief, and
the three `family.md` records (force-added, matching precedent since `build*` is ignored).

## Evidence retained this run

- `build/verification-logs/verify-67ad8cf3…/` — the authoritative batch gate.
- `build/verification-logs/campaign-q100-focused/` — `q100-scenario.log` (22 tests, EXIT=0),
  `q100-registry.log` (6 tests, EXIT=0), `q100-clippy.log` (EXIT=0), `q100-card-evidence.log`
  (3679 maps, EXIT=0). Round 1 specifically asked for these and they now exist.
- `build/campaign/queue-v100/review/` — manifests, hashes and snapshots r1/r2/r3.
- `build/campaign/queue-v100/review-rounds.md` — both rounds, every finding, every disposition.

## Deviations and judgement calls

- **Queue expanded rather than forced.** Only 20 candidates were clean on the first pass for the
  cohorts that looked promising; three families were admitted and the rest held rather than padded.
- **`review-brief.md` says 36 product files while the manifest has 32.** A reviewer flagged it; the
  digest check uses the manifest's own list, so it is description-only and was left as an accepted
  nit rather than re-freezing a reviewed bundle.
- **No engine change and no new issue.** `blocked.tsv` is byte-identical to the base (82 rows).

## Next

Validated leads, none admitted (with the reason):

- **`protection from <quality>`** (8) — still 6/8 name a subtype or colour count `ProtectionQuality`
  cannot express. A subtype leaf remains the highest-value capability gap in this pool.
- **`Wither` + rider** (Boggart Ram-Gang, Juvenile Gloomwidow, Oona's Gatewarden, Rustrazor Butcher)
  — every rider ships, but the shared entry is one keyword, so it is a keyword list rather than a
  composition. It would qualify under the *simple single-primitive* band if a reviewer accepts
  "keyword + independent rider" as that band; the previous family (Threshold) did exactly that and
  was accepted, so this is the cheapest next family.
- **`Creatures you control have haste`** (Samut, Fires of Yavimaya, Emblem of the Warmind) — blocked
  only by Emblem's `enchant creature you control` line having no authored analogue.
- **`Forestcycling` triad** (Elvish Aberration, Timberland Ancient, Wirewood Guardian) — same
  keyword-list shape as Wither.
- **`Flashback` + discard-draw** — Electric Revelation is the only coherent second member found.

## Environment

Disk ran 13 GiB free against the gate's 10 GiB requirement. No `cargo clean` was needed.

**Hash discrepancy carried forward for the sixth time:** the campaign brief states the pinned rulings
SHA-256 as `3ee07dbf…`. No file in the tree has that hash; `build/campaign/source/rulings.jsonl.gz`
hashes to `84f4c793…`, which its own `.meta.json` and every queue script asserts. The brief forbids
fetching or switching the pinned rulings, so the on-disk file was used and its hash asserted.

## Lessons

- **The vacuous-test defect is now the dominant failure mode**, five runs running. The specific
  pattern to check first for *targeting* cards: does the fixture materialize the characteristics the
  target filter tests? A planeswalker injected without loyalty dies to CR 704.5i and silently
  satisfies any "destroyed a planeswalker" assertion.
- **The second pattern: insufficient-resource rejections.** A negative test that supplies less than
  the printed cost proves nothing about which rule rejected it. Give the cast exactly enough units
  that only the rule under test can be the reason.
- Re-freezing after post-review nits and then checking that the product diff is exactly the nit files
  is cheap and makes the gate-coverage claim provable.
