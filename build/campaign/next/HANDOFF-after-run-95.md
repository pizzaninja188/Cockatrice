# Handoff after run 95 — three families reviewed, gated and pushed

## Outcome

Queue-v95 batch A: three families, 13 cards, one consolidated full gate on the final reviewed
bytes. This reaches the session's three-family cap.

| Family | Cards | Review | Gate |
|---|---|---:|---|
| 01-affinity-lands-and-enchantments | 6 | r1 CHANGES REQUIRED (2 blocking), r2 CHANGES REQUIRED (1 blocking), r3 evidence fixes only | Pass |
| 02-kicker-entry-counters | 4 | r1 **APPROVE**, r2 **APPROVE** | same |
| 03-etb-tapped-keyword | 3 | r1 CHANGES REQUIRED (2 blocking, bundle only), r2 CHANGES REQUIRED (2 CR numbers) | same |

Cards: Myr Enforcer, Frogmite, Tangle Golem, Oxidda Golem, Razor Golem, Brine Giant; Academy Drake,
Shalai's Acolyte, Stronghold Confessor, Ghastly Gloomhunter; Carrion Crow, Custodian of the Trove,
Undersea Invader.

## Queue expansion

Queue-v94 was fully delivered, so `build/campaign/queue-v95/` was created. Four scans were run and
the **methodological finding is that all three earlier scans are wrong in a different way**:

1. `queue-v94/tools/strict_scan.py` keeps printed mana symbols literal (the v94 fix) but still treats
   a printed keyword line as supported merely because *some* shipped card prints it. 27 groups at 3+,
   and its largest group is 10 must-attack cards of which seven ride untyped Echo/Madness/Dash/
   Infect/Unearth.
2. `queue-v95/tools/typed_scan.py` adds a keyword whitelist from the `Keyword`/`SpellKeyword` enums.
   **Wrong in the other direction** — it rejects Kicker, Cycling, Equip and Echo, which are authored
   structurally (cast-cost group, hand-zone activated ability, `Equip` effect, upkeep trigger) rather
   than as `Keyword` variants. 2 groups.
3. `queue-v95/tools/fullset_scan.py` requires the complete normalized clause set to match an
   implemented card byte-for-byte. Too strict: 3 groups, all of them cycled land/keyword shells.
4. `queue-v95/tools/cohort_scan.py` — **the one to reuse.** Same hard gate as (3) but treats keyword
   lines as independent typed riders. 7 cohorts at 3+.

The gate in (4) is the reusable idea: a candidate cannot enter a cohort unless *every* clause already
exists on an implemented card. That is necessary but not sufficient; a reviewer still confirms the
typed destination. It eliminates the entire untyped-keyword class of false positives.

## What this run had to solve

**The reviews found three real defect classes, and none of them were card data.**

1. **`freeze.py` was a stale copy-forward.** The v95 freeze script was copied from v94 and still
   listed the *previous* round's `q94-*` family records and `q94` logs in `FAMILY_RECORDS` /
   `EVIDENCE_PATHS`. The result: the manifest hash-pinned ten unrelated q94 files and **zero** q95
   family records, so a post-freeze edit to the very document that calls itself "the delivery
   evidence" would have been undetectable. The family-03 reviewer caught it by grepping the manifest.
   Fix: rewrite both lists for the current round, and re-run the freeze.

2. **A tautological "falsifiable" assertion.** Brine Giant's pinned ruling says the cost reduction
   never changes the spell's mana value. The first fix asserted `mana_cost.mana_value() == 7` — which
   re-derives 7 from the same RON literal the engine reads, so an engine that folded the reduction
   into the spell's mana value would still pass. The round-2 reviewer proved it by observing that
   nothing linked 7 to the 5 mana actually paid. Correct fix: read the **stack spell's** derived
   characteristics (`e.characteristics(stack).mana_value`). Verified falsifiable by mutating the
   expectation to 5: the test then fails with `left: 7, right: 5`.

3. **Two wrong CR numbers.** `500.4` (effects expiring) was cited for the mana-pool-empty rule, which
   is `500.5`; `502.2` (day/night) was cited for the untap turn-based action, which is `502.3`. Both
   are corpus-wide habits — the `500.4` miscitation already exists in `q78_ritual_mana.rs` and the
   q78 family record — but they were wrong in the new bytes too. Worth a future mechanical sweep.

**Two focused reds were the tests themselves, and both were worth the cost.**

- The first flash canary granted mana *before* ending the turn. A mana pool empties at end of turn,
  so it failed with `not enough mana in pool`. This is a genuinely useful discovery about the harness
  ordering: any instant-timing test must grant mana after the turn change.
- The first untap test broke its loop on `TurnStep::Upkeep` with `turn_instance > starting`, which
  returns too early. The shipped `enters_tapped_creatures_batch` idiom (break on `active_player_id`)
  is the one that works.

## Review

Two independent read-only rounds, three reviewers per round dispatched together, plus a policy-level
round 3 for evidence/CR corrections only. Full detail in
`build/campaign/queue-v95/review-rounds.md`.

- Round 1: `manifest-r1.json` SHA-256
  `a18180f13ff7dfb6c91ecc300b29fd74e23cd1a719fc5cd9ed20cb302136ebce` (75 entries).
  Verdicts: 01 CHANGES REQUIRED (2), 02 APPROVE, 03 CHANGES REQUIRED (2).
- Round 2: `manifest-r2.json` SHA-256 (as reviewed)
  `bf852d2606d4224fe199905f5514c947aadd3ead7c4d87f90c973af19133747c` (74 entries).
  Verdicts: 01 CHANGES REQUIRED (1), 02 **APPROVE**, 03 CHANGES REQUIRED (2 CR numbers).
- Round 3 not reviewed, per policy: every remaining finding was evidence, CR citation or wording.
  `manifest-r3.json` SHA-256 `03b5be82d58eb6eded132dd600e475de196ba795d9df59ffbbb18d8b9064fa36`.

Every reviewer independently recomputed the manifest digest and every entry hash. **A manifest digest
in this campaign is only meaningful as "the bytes that reviewer saw"** — because the manifests pin
live paths rather than snapshots, regenerating after a fix changes the digest and the reviewed bytes
are unrecoverable. Round 1 and 2 digests are therefore recorded in `review-rounds.md` rather than
in the manifest files themselves. This is a real limitation of the pattern and worth fixing: a true
snapshot (tar of the frozen paths) would make r1/r2 re-verifiable.

## Delivery

Product commit `ad30a7cf3`; remote `ad30a7cf3b5f5a7abc16b7c8bf8d79fe2046693f` on
`origin/card-campaign`, verified by `git fetch` + `git rev-parse`. Staged paths were the thirteen card
RONs, thirteen review maps, the two new test files, the two test-registration files, `CARDS.md`,
`oracle_fingerprints.tsv` and the three tracked `build/campaign/families/q95-*/family.md` records; the
queue directory stays ignored, matching the v88–v94 precedent.

### Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the whole
batch on the final reviewed bytes: gate `verify-0261b248-5cdf-47df-9ca2-6d6153ff5041`, **Status Pass,
ExitCode 0**. Environment, `git diff --check`, CardData, the card-data dependency boundary, five
package format checks, `cargo clippy --all-targets -- -D warnings`, and the full Rust suite. All 22
q95 test instances observed passing with zero failures in `20261129-073931-048-Rust-tests.log`.

## Evidence

Retained logs: `build/verification-logs/{red,green}-q95-registry.log`,
`green-q95-scenario.log`, `clippy-q95.log`, `fmt-q95.log`, `refresh-q95.log`. The consolidated gate
log is `build/campaign/queue-v95/gate.log` with its `build/verification-logs/verify-*/summary.json`.

Note: `refresh-q95.log` is a re-saved copy of the 02:57 refresh run, not a second execution. The
fingerprints were refreshed once, before the final gate, and the diff was inspected (13 rows added, 13
`CARDS.md` flips, no unrelated drift). Re-running the refresh now would report `changed: false`.

## Next

Queue-v95 is exhausted and the session has reached its three-family cap. Best next leads, **none
validated to family quality**:

- **Affinity is now the richest shape.** Three more members are authorable and were confirmed by the
  family-01 reviewer: Spire Golem (Islands + flying), Angelic Observer (Citizens + flying),
  Sky-Blessed Samurai (enchantments + flying). Together with the six just delivered that is a
  nine-card parameter family, or a four-card "affinity plus flying" cohort. These are pure parameter
  values on `BattlefieldCountGenericReduction` — the lowest-risk expansion available.
- `this creature can't block.` — 7 raw, but four ride horsemanship/fear/dash/unearth (all untyped),
  so only Iron-Barb Hellion is fully covered. Still not a cohort.
- `{M}: this creature gets +N/+M until end of turn` — 6 raw, but echo/dash/mountaincycling/infect
  riders leave only two.
- `~ deals N damage to any target` (6) and `to target creature` (5) — suspend/spectacle/wither/madness
  riders leave too few.
- `at the beginning of the end step, sacrifice this creature.` — 3 typed (Spark Trooper, Arc Runner,
  Groundbreaker), and still **no shipped card pairs `AtBeginningOfEndStep` with
  `Sacrifice(subject: Source)`**. This remains the best deliberate capability probe.
- `protection from <quality>` — 8 cards, but `ProtectionQuality` is `Color(..)` or `CardType(..)` only
  and every candidate names a creature subtype or `monocolored`/`multicolored`. Needs new typed
  support, not a family.
- Echo, Exalted, Bushido, Freerunning, Unearth, Foretell, Megamorph, Split second, Infect, Devoid,
  Spectacle, Surge, Madness, Morph, Horsemanship, Fear, Dash, Fading, Suspend, Bestow, Mountaincycling,
  Banding and Affinity-as-a-keyword have **no typed support**. Kicker, Convoke, Cycling, Equip and
  Echo-as-a-trigger *do* ship.
- Blockers `#515`-`#540` stay excluded. No row was retried; no new blocker appeared.

## Reusable tooling from this run

- `build/campaign/queue-v95/tools/cohort_scan.py` — the clause-gated cohort scan. **Use this first
  next time**; the v94 strict scan overcounts untyped keywords.
- `build/campaign/queue-v95/prepare.py` — revalidation against both bulks + live state, and exact
  source/rulings packets per card.
- `build/campaign/queue-v95/freeze.py r1|r2|r3` — separate manifests per round. **But check
  `FAMILY_RECORDS` and `EVIDENCE_PATHS` every time**; it was copy-forwarded stale once already.
- `build/campaign/queue-v95/review-rounds.md` — the pattern for preserving reviewed digests when the
  manifest pins live paths.
- The mana-pool/turn-boundary lesson: **grant mana after `end_active_turn`** in any instant-timing
  test.

## Environment

`cargo clean --profile dev` remains the disk recovery. The dev target directory is large; the gate
prunes build evidence older than 14 days by default, so do not read a missing old log as lost
delivery evidence.
