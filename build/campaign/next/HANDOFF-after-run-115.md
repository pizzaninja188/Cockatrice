# Handoff after run 115 (queue-v110 delivered)

## Result

Three ready families, eleven cards, delivered on `card-campaign`:

- `q110-01-typecycling-riders` — Noble Templar, Shoreline Ranger, Furnace Host Charger,
  Twisted Abomination
- `q110-02-flashback-sorceries` — Abandon the Post, Nightbird's Clutches, Scour All Possibilities,
  Shattered Perception
- `q110-03-defender-activations` — Shire Scarecrow, Suspicious Bookcase, Battle Rampart

Product commit `a90b9393e` on `origin/card-campaign`; remote SHA
`a90b9393e245b959271d585ec3a9525dd2433948`, verified with `git ls-remote`.

Batch gate `verify-11209e74-bbaa-4723-b30b-2202afce8c74` **PASS exit 0**, one consolidated queue-v110
run (`-Side Rust -CardData -CardsXml build/campaign/source/cards-validation.xml`) on the frozen final
tree: verification environment, `git diff --check`, CardData, the card-data dependency boundary, five
package format checks, `cargo clippy --all-targets -D warnings`, and the full Rust suite.
**12,736 tests passed, 0 failed**, including all 34 `q110` test names. No engine, protobuf, relay or
client file changed.

## Queue-v110 selection

Expanded because queue-v109 was exhausted. Ready pool **348** (down 13 from v109's 361).

| Tool | Result |
|---|---|
| `fullset_scan.py` | still 1 exact-shape group at 3+ (`protection from`, 8 members, all unrepresentable) |
| `subset_cohorts.py` | 27 cores |
| `pair_cores.py` | 1 core (`enchant creature` + `+X/+X`, 4 members) |
| `profile.py` | 348 ready, 308 distinct shapes |
| `keyword_sets.py` | 9 pure-keyword cards, 8 sets, 0 at 3+ |

A new `queue-v110/ready_pool.py` reproduces the ready pool from the same gate and answers per-name
membership questions. `queue-v110/analogues.py` prints, for one candidate card, the implemented cards
that already author each of its clauses — the fastest way to start a family next time.

## Review rounds

Round 1 was dispatched to three reviewers in one message on the r1 bundle **da25c6f3…**. **All three
returned changes required**, and every finding was an evidence defect rather than an identity or
payload error:

- **Family 01:** the Twisted Abomination ruling disposition claimed a cycle event no test observes and
  no disposition named its test.
- **Family 02:** the Shattered Perception flashback leg could deck the player; Nightbird's Clutches'
  restriction was never behaviourally tested; target legality was unproven; the stack mana value was
  only asserted in prose and the Shattered Perception comment said 2 where the printed value is 3; the
  direct-graveyard ruling was overclaimed; and the graveyard-priority ruling was marked N/A with a
  false reason.
- **Family 03:** the Bookcase block-offer assertion had no positive control; the Bookcase and Rampart
  registry tests did not assert the one-creature target group; and the Scarecrow's exact per-turn limit
  variant was unasserted.

All were fixed with real behavioural evidence. Round 2 (delta) on bundle r2 **28ac98c5…** returned
**APPROVED** from all three reviewers. Remaining items were accepted evidence-only nits and were applied
without a third round: exact activation-prohibition wording, standalone test names per disposition,
`reveal`/`shuffle` wording, binding the creature filter in the registry assertion, explicit no-loss and
mana-pool assertions, corrected map paths and `covers` text, and removal of leftover dummy bindings.

## Probes run

Each applied, observed red for the intended reason, restored byte-identically with md5 compared:

- Nightbird's Clutches `spell_effect` emptied → all four restriction scenarios fail.
- Shattered Perception `Discard(quantity: All) → Exact(2)` → the hand-exchange counts fail.
- Noble Templar `required_subtypes: ["Plains"] → ["Island"]` → the subtype and rider-separation tests
  fail.
- Suspicious Bookcase `keywords: [Defender] → []` → the cannot-attack and keyword tests fail.

The final red run on the frozen bytes with all eleven RONs absent failed **34 of 34** tests with
**0 vacuous passes** (`build/campaign/queue-v110/families/01-typecycling-riders/evidence/`), after two
initial vacuous passes — a missing-card "target rejection" and a fingerprint guard that did not require
registration — were caught and fixed with explicit registry-presence assertions.

## Corrections made during authoring (carry forward)

1. **`{N}` plus a colored pip is `c: N` plus that pip**, not `N` colorless. `{5}{W}` is `w:1, c:5`;
   `{1}{R}` is `r:1, c:1`. Two families mis-mapped this on the first pass.
2. **"Can't block" targets the would-be blocker.** The restriction tests must make the chosen creature
   the defender's creature, and the observable is the defender's `legal_block_pairs`; testing it as an
   attacker silently tests nothing.
3. **Mana pools empty at every step change (CR 500.4).** Grant mana after advancing to the step where
   the activation happens.
4. **`end_active_turn` stops in the next turn's upkeep.** Advance that turn to `Main1` with two
   `pass_priority_round`s before ending it in turn.
5. **A scry-then-draw Program parks its choice while the spell is still on the stack**, so
   `resolve_entire_stack_two_player` alone cannot cross it; use `pass_both_players_with_batch` and
   submit the choice. Keeping both looked-at cards then publishes a second ordered top-order prompt.
6. **A fingerprint row must be paired with a registration assertion**, or the guard passes in the red
   state. Same for any "illegal target rejected" test: require the definition first.
7. **`inject_creature_on_battlefield` clears summoning sickness.** Set `summoning_sick = true`
   explicitly when the test is about a haste grant.
8. **Selecting a target in the wrong priority window** yields `not your priority`; after a legal block
   is recorded the active player holds priority again (Manifold Key's reviewed fixture is the model).
9. **Probing needs a compile-clean mutation.** A `Draw(count: Fixed(2))`-style probe is rejected at
   load, which proves nothing about resolution; use an admitted mutation (`Exact(2)` for `All`).

## State to resume from

- Queue-v110 is exhausted. The next session expands queue-v111 from the current tree.
- `blocked.tsv` unchanged this run: #515, #518–#525, #529, #530, #532, #540 remain authoritative for
  this tree. Several of those issues are now closed upstream (#515, #518, #519, #521–#526, #529, #530,
  #540); after a rebase, re-check the closed ones and clear rows whose cards now ship. #520 and #532
  are still open.
- Ready pool roughly 337 cards after this batch.
- Deferred cohorts worth revisiting (recorded in `queue-v110/selection.md`): the remaining
  `enchant creature` + `+X/+X` four, the bare `choose one —` frame, the `cycling {2}` remainder, and
  `protection from <quality>` as the top capability ask.
- Fingerprint refresh produced exactly 11 new rows and 11 checklist flips, no unrelated drift.
- Disk note: the pre-gate run failed the 10 GiB reserve at 7.8 GiB free; `cargo clean --profile dev`
  freed 35.2 GiB and the gate then passed cold.

## Recurring brief hash line

`rulings.jsonl.gz` is `84f4c793…` on disk and in its own `.meta.json`; `3ee07dbf…` appears in no
file. Sixteenth recording.
