# Handoff after run 114 (queue-v109 delivered)

## Result

Three ready families, thirteen cards, delivered on `card-campaign`:

- `q109-01-protection-riders` — Needlebug, Tel-Jilad Archers, Woodlot Crawler, Mountain Yeti
- `q109-02-etb-token-riders` — Wakandan Shield Guard, Attended Knight, Voice of the Provinces,
  Aspiring Aeronaut, Broodmate Dragon
- `q109-03-during-your-turn` — Hookblade Veteran, Shuttle Ace, Skilled Battlecarver, Skophos Reaver

Product commit `5598321aa` on `origin/card-campaign`; remote SHA
`5598321aa164cc70b228b7efc70fec091406020c`, verified with `git ls-remote`.

Batch gate `verify-3316f064-e4ee-466b-9890-96e3e1de5eba` **PASS exit 0**, one consolidated
queue-v109 run (`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`) on the
frozen final tree: verification environment, `git diff --check`, CardData, the card-data dependency
boundary, five package format checks, `cargo clippy --all-targets -D warnings`, and the full Rust
suite. **12,702 tests passed, 0 failed**, including all 25 `q109` test names. No engine, protobuf,
relay or client file changed.

## Queue-v109 selection

Expanded because queue-v108 was exhausted. Ready pool **361** (down 9 from v108's 370).

| Tool | Result |
|---|---|
| `fullset_scan.py` | still 1 exact-shape group at 3+ (`protection from`, 8 members, 6 unrepresentable) |
| `subset_cohorts.py` | 27 cores |
| `pair_cores.py` | 1 core (`enchant creature` + `+X/+X`, 4 members) |
| `profile.py` | 361 ready, 318 distinct shapes |
| `keyword_sets.py` | 11 pure-keyword cards, 10 sets, 0 at 3+ |

The `protection from` headline changed shape: family 01 groups on the typed `protections` field plus
one shipped rider, not on the single-clause `protection from` shape. That admits the four cards whose
quality is a color or `Artifact` while the ten qualities the model cannot express stay rejected.

## Review rounds

Round 1 was dispatched to three reviewers in one message on the r1 bundle. **All three returned
changes required.** The findings were real:

- **A vacuous prevention assertion** (family 01): survival plus a current-characteristics power read
  do not prove the combat damage step ran. Fixed with a paired neutral-blocker control.
- **A vacuous blocking assertion** (family 03): Hookblade Veteran's flying half asserted only that
  the ground pair was absent, which is also true of an empty offer list. Fixed with a reach
  positive control; the test was renamed `…flying_restricts_blocking`.
- **An unpinned payload** (family 03): Shuttle Ace's `GainLife` was never inspected. Now pinned to
  `GainLife { amount: Fixed(2), who: Controller }`.
- **An overclaiming record** (family 03): the nine madness ruling legs were claimed but not all are
  exercised anywhere, and the family was called "five". Corrected to claim only the printed static.
- **A gate-blocking hygiene defect** (family 02): an unused `ScenarioCommandExt` import would have
  failed `clippy -D warnings`, and `q109_batch_b.rs` was not rustfmt-clean. Both fixed.
- **Unverifiable freeze identity** (all): no manifest existed. Now reproducible from
  `build/campaign/queue-v109/review/manifest-r2.json` (per-path SHA-256 rows plus the exact recipe).

Round 2 (delta) on bundle r2 `da74685d…`: family 03 **approved**; families 01 and 02 **changes
required on evidence citations only** — a stale red-run citation, stale green citations, one further
vacuous `control.damage == 0`, an unused `Rejection::ColoredSpell.mana` field, a wrong Forestwalk
analogue (Anaconda is Swampwalk; Emerald Oryx is correct) and wording nits. All were accepted as
evidence-only nits and fixed without a third round, per the review contract. A fresh all-thirteen-
RONs-absent red was then run on the frozen bytes.

## Probes run

Each applied, observed red for the intended reason, restored byte-identically with md5 compared:

- Tel-Jilad Archers `keywords: [Reach]` removed → the reach control fails.
- Woodlot Crawler `Landwalk "Forest" → "Island"` → the landwalk test fails.
- Needlebug `protections` removed → the equip rejection test fails **for the protection reason**.

  **This probe caught a real defect and so did not fail on the first attempt.** The original reject
  leg equipped an *opponent's* artifact-protected creature with the caster's own Bonesplitter, so
  removing `protections` still rejected the activation for "not your creature". The probe passed, the
  test was rewritten to equip a creature the same player controls, and the probe then failed
  correctly. Carry this forward: an equip-based protection test must target a creature the equipment's
  controller controls, or the rejection is about control, not protection.
- Broodmate Dragon token `dragon_r_4_4_flying → wurm_g_5_5_trample` → the token-identity test fails.
- Skophos Reaver `delta_power: 2 → 3` → the on-turn power assertion fails.

## Intended red

Fresh run on the final frozen bytes with all thirteen RONs absent:
`build/verification-logs/20261208-082059-620-q109-r2-red-final-bytes.log` — **17 of 17** fail. The
batch_a set all fail with `MissingCard`/registry assertions, so none passes vacuously in the red
state (the earlier r1 red had three vacuous passes; that was one of the round-1 findings).

## Corrections made during authoring (carry forward)

1. **`protection from artifacts` is about the SOURCE being an artifact.** Naturalize is a green
   instant and may legally target an artifact creature. Any future protection-from-a-type test must
   pick a source that genuinely carries the type.
2. **`inject_creature_on_battlefield` builds every fixture body as a generic 2/2.** Printed bodies
   are not observable through that helper. Use `move_ready_to_battlefield` or a real cast when a test
   depends on the printed P/T, and do not justify an assertion with a printed body the fixture
   overrides.
3. **`grant_pool` seeds 9 of each color**, so "the pool drains to zero" is a wrong assertion. Assert
   a debit delta instead.
4. **Mana gifts are literal slots, not costs.** `{2}{W}` is `w:1, c:2`, not `w:2, c:1`. Three
   families mis-mapped this on the first pass.
5. **`apply_ability` attaches the Equipment, so `attached_to` lives on the Equipment**, not on the
   creature — and only after resolution.
6. **A rejected block does not mean `blockers_declared` is false.** Use the offer list plus the
   `declare_blockers` error, as `protection_cycle_batch` does.
7. **Off-turn tests cannot re-run `advance_to_main1_from_game_start`**; it asserts the fresh turn's
   upkeep step. Use the reviewed flash fixture's `end_active_turn` + two `pass_both_players` +
   opponent pass, then assert `TurnStep::Main1`.

## State to resume from

- Queue-v109 is exhausted. The next session expands queue-v110 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532, #540 remain authoritative.
- Ready pool roughly 348 cards after this batch.
- Deferred cohorts worth revisiting (recorded in `queue-v109/selection.md`): the remaining
  `enchant creature` + `+X/+X` four, the `cycling {2}` remainder (Drifting Djinn, Lay Claim,
  Marshaling Cry), Arcum's Astrolabe's `{S}` presentation question, and the bare `choose one —`
  frame.
- `protection from <quality>` is still the top capability ask: the ten qualities that need a new
  typed `ProtectionQuality` leaf are listed in `queue-v109/selection.md`.
- Fingerprint refresh produced exactly 13 new rows and 13 checklist flips, no unrelated drift.

## Recurring brief hash line

`rulings.jsonl.gz` is `84f4c793…` on disk and in its own `.meta.json`; `3ee07dbf…` appears in no
file. Fifteenth recording.
