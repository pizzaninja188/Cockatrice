# queue-v103 family 03 — end-step elementals

Three creatures whose shared typed entry is the mandatory beginning-of-end-step sacrifice, each with
a printed keyword list.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-end-step-elementals |
| Cards | 3 |
| Band | simple single-primitive (3–10) |
| Queue | `build/campaign/queue-v103/` |
| Batch gate | **`verify-ba62bee3-2ada-4b4f-a250-dfcca5323fd9` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-one-or-both, 02-any-color-rocks and 03-end-step-elementals (one consolidated gate for the batch, 10 cards) |
| Status | **verified: round-1 fixes applied, round-2 delta review approved (family 01: two accepted evidence-only nits applied after the delta freeze), batch gate exit 0** |

## Cards

| Card | Oracle ID | Cost | Type | Body | Keywords |
|---|---|---|---|---|---|
| Arc Runner | `9bbee1a5-2eb0-4fad-9524-4ad9cc5ca998` | `{2}{R}` | Creature — Elemental Ox | 5/1 | Haste |
| Groundbreaker | `a14dc46f-b790-458e-8821-0c5646188680` | `{G}{G}{G}` | Creature — Elemental | 6/1 | Trample, haste |
| Spark Trooper | `3c82389c-7442-4599-89a0-fb2482e727a3` | `{1}{R}{R}{W}` | Creature — Elemental Soldier | 6/1 | Trample, lifelink, haste |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v103/families/03-end-step-elementals/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 0 / 1 / 0.

1. **Groundbreaker 2007-02-01:** *"The creature is sacrificed at the end of every turn in which it is
   on the battlefield. There is no choice about what turn to sacrifice it."* — **EXERCISED** by
   `q103_end_step_elementals_the_sacrifice_is_not_optional` (only the source leaves, and no choice
   prompt is raised) and by
   `q103_end_step_elementals_the_sacrifice_triggers_at_an_opponents_end_step` (the trigger is not
   scoped to its controller's turn).
2. **Arc Runner and Spark Trooper have no pinned ruling.** That absence was read from the pinned
   rulings file rather than assumed; both files exist and are empty for those Oracle IDs.
3. **CR 513.1 / 603.2b:** the trigger is put on the stack at the start of the end step and resolves
   before the step ends. — **EXERCISED** by the Arc Runner canary, which asserts the stack is
   non-empty and the creature is still on the battlefield before resolution.
4. **CR 701.21a:** the source's controller sacrifices it. — **EXERCISED** by the graveyard-zone
   assertions.
5. **CR 702.10b-c:** haste lets the creature attack and use `{T}` abilities as soon as it comes
   under its controller's control. — **EXERCISED** by the Spark Trooper canary,
   which attacks on the turn it was cast.
6. **CR 702.19a-b:** trample assigns excess combat damage to the defending player after lethal is
   assigned to each blocker. — **EXERCISED** by the same canary (2 lethal to the blocker, 4 to the
   player).
7. **CR 702.15a-b:** lifelink causes its controller to gain that much life as part of the damage
   event. — **EXERCISED** by the same canary (six damage dealt, six life gained).

## The stable typed shape

One `triggered_abilities` entry:
`AtBeginningOfEndStep(player: AnyPlayer)` with `effect: [Sacrifice(subject: Source)]`, no
`intervening_if`, and no `targeting`. That is the reviewed Ball Lightning / Glitterfang shape. The
only per-card variation is the printed keyword list.

## Why this is one family

The trigger is a single typed primitive shared byte-for-byte across the three cards, and the only
difference is the printed keyword list. The registry test pins the exact trigger object, the
`AnyPlayer` scope and the keyword list per card, so a future change that narrowed the scope or moved
the sacrifice to a choice would fail. The band is the simple single-primitive band, not a keyword
list: the shared entry is the trigger, and the keywords are riders.

## Canaries

- **Simplest: Arc Runner.** One keyword and the trigger.
- **Hardest: Spark Trooper.** Three keywords, each proven functional rather than merely stored.

## Intended red, then green

The family-03 scenarios were red first (`MissingCard("arc_runner")` on the unimplemented tree), then
green after the three RON files landed. After green, these mutations were applied one at a time,
observed failing for the intended reason, and restored:

| Mutation | Observed red |
|---|---|
| Spark Trooper: drop `Lifelink` from the keyword list | `CR 702.15a-b: lifelink gains life equal to all six damage dealt` (20 vs 26) |
| Groundbreaker: `AtBeginningOfEndStep(player: AnyPlayer → Controller)` (first attempt) | **PASSED** — no scenario put the source on the battlefield during an opponent's turn, so the scope was not observable. A new opponent-end-step scenario was added first. |
| Groundbreaker: same scope mutation (after adding the scenario) | `the trigger fires at the opponent's end step too` (Battlefield vs Graveyard) |

The mutated bytes are not archived; each row names the exact edit. The mutation itself was
restored, though the delivered RON comment text was later reworded for the corrected CR citations,
so the delivered bytes are not byte-identical to the pre-mutation copies.

## Tests

- `tricerules-core/tests/scenario/q103_batch_c.rs` — **5 actual-card scenarios**.
- `tricerules-cards/tests/q103_batch_c.rs` — **3 registry tests**.
- Focused run: `cargo test -p tricerules-core --test scenario q103_end_step_elementals` (5 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q103_end_step_elementals` (3 tests), both
  green.
- Family tests: **5 scenario + 3 registry**.

Scenario coverage: the Arc Runner stack-then-sacrifice canary, the shared sacrifice on all three, the
mandatory no-choice path with a bystander creature, the opponent-end-step scope, and the Spark
Trooper haste/trample/lifelink canary.

## Presentation

Each card maps its two printed lines in `authoring/review-maps/`:

- Arc Runner line 1 → `/faces/0/keywords`, line 2 → `/faces/0/triggered_abilities/0`;
- Groundbreaker and Spark Trooper the same two-line shape, each including the
  `EffectSubject::Source` primitive reference.

All three maps resolve every `typed_paths` entry; `check-card-evidence.ps1` reports the full-corpus
PASS.

## Evidence and limitations

- Fingerprints: three family rows added to `presentation/oracle_fingerprints.tsv`; the reviewed diff
  contains only the ten batch rows and the checklist flips.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no mana provenance, no cost choice.
- The cited Ball Lightning analogue lives at `data/generated/b/ball_lightning.ron` and was generated
  from an older bulk snapshot; the three new cards were checked against the pinned
  `1cee09ee…` bulk. The analogue supplies the trigger shape, not the identity.
- **NOT EXERCISED:** no scenario ends the turn while the creature is in a non-battlefield zone; the
  trigger exists only on the battlefield, which is the engine's ordinary trigger-source gating.
