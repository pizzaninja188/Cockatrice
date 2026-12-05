# 02-dies-may-draw — three optional dies-draw creatures

- Queue: `build/campaign/queue-v93` (ignored; this tracked record is the delivery evidence).
- Cards: 3.
- Band: multi-clause composition (3).
- Status: **verified**. Independent read-only review round 1 then round 2 delta (both
  bundles hash-verified); batch gate `verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8` **Status Pass, ExitCode 0** covering all three
  queue-v93 families (01-exile-until-leaves..03-first-strike-grant, 9 cards);
  commit `5b2ddb2d8`, remote `5b2ddb2d856f8c9ec54ad39a8b872cb86d19ff22` on `origin/card-campaign`.
- Pinned bulk: SHA-256 `1cee09ee1ac70977c46171f4abf5cdfe170ab43bc32232af9138404e27524ce6`.
- Pinned rulings: SHA-256 `84f4c793e6d4f1256206b915da007111e1a445fe7cad99147802086454e8a95d`.

## Typed shape and analogue

Each card prints `When this creature dies, you may draw a card.`, optionally preceded by `Flying`.
The trigger is `TriggerCondition::WhenSelfDies` with `effect: [Draw(count: 1)]` and `may: true`.

- `WhenSelfDies` is the shipped dies trigger **Darkslick Drake**, **Anodet Lurker**, **Abyssal
  Gatekeeper**, **Adorned Crocodile** and dozens more carry.
- `may: true` is the CR 603.5 optional-trigger declaration **Garruk's Packleader** and **Goblin
  Arsonist** carry. `resolution::optional_triggered_ability_branch` converts a non-programmed,
  non-modal, untargeted `may` ability into a `ResolutionBranchDef` whose `effects` are the ability's
  own effect list, so declining performs nothing and accepting draws one card.

| Card | Oracle ID | Card cost | Static line | Body |
|---|---|---|---|---|
| Surveilling Sprite | `449142ff-7190-471b-99a5-f77095a827dd` | `{1}{U}` | Flying | 1/1 |
| Oculus | `e793ede9-044a-44e9-bc9c-99b0034503eb` | `{1}{U}` | — | 1/1 |
| Aven Fisher | `69a72414-d02f-4a5c-b5c9-8941bb181f61` | `{3}{U}` | Flying | 2/2 |

## Exact Oracle text (pinned bulk)

- Surveilling Sprite — `Flying` / `When this creature dies, you may draw a card.`
- Oculus — `When this creature dies, you may draw a card.`
- Aven Fisher — `Flying (This creature can't be blocked except by creatures with flying or reach.)` / `When this creature dies, you may draw a card.`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins,
identical on the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins, present in `build/campaign/source/cards-validation.xml`, absent
from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md` at admission
(the refresh flipped all three to `[x]`), and absent from `blocked.tsv` and `queue-exclusions.txt`.
See `build/campaign/queue-v93/revalidation.tsv`.

## Pinned rulings

**None.** All three ruling extracts under
`build/campaign/queue-v93/families/02-dies-may-draw/rulings/` are empty. The behaviour is the
printed text: CR 603.6c/700.4 (the trigger fires when the source moves from the battlefield to a
graveyard), CR 603.5 (the printed "you may" is a resolution choice), CR 121.1 (draw) and CR 608.2
(effects resolve in order). CR 700.4 matters for the negative case: leaving the battlefield to
**exile** is not dying, so the trigger must not fire.

## Copy-from and differences

Copy `darkslick_drake` for the flier-plus-dies-draw shape and `goblin_arsonist` for the `may: true`
declaration. Differences: Oculus prints **no** keyword line at all (the only one-line member), and
Aven Fisher's Oracle text prints the Flying reminder parenthetical where Surveilling Sprite's does
not. Those text differences are presentation-shaped, not behavioural; the fingerprint rows record
them.

## Rules evidence

CR 702.9a-b (flying), CR 603.6c (a "dies" trigger fires from battlefield to graveyard), CR 700.4
(the definition of "dies"), CR 603.5 (optional triggered ability), CR 121.1 (draw) and CR 608.2c
(order of effects). No MTG rules surface area beyond these.

## Semantic evidence

- `scenario q93_batch_a::q93_dies_canary_simplest_oculus_draws_when_it_dies`
- `scenario q93_batch_a::q93_dies_canary_hardest_aven_fisher_flying_and_optional_draw`
- `scenario q93_batch_a::q93_dies_cards_draw_exactly_one_when_they_die`
- `scenario q93_batch_a::q93_dies_cards_may_decline_the_draw`
- `scenario q93_batch_a::q93_dies_cards_do_not_trigger_from_exile_or_hand`
- `mechanic_registry::q93_batch_a::q93_dies_may_draw_maps_definitions`
- `mechanic_registry::q93_batch_a::q93_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Oculus** — one printed line, one colored pip, no keyword. Its canary casts it for
  exactly `{1}{U}`, asserts the printed 1/1 body, asserts it has **no** keyword, kills it with a real
  Lightning Bolt from the opponent (the dev move command bypasses the trigger pipeline and cannot
  be used here), then asserts the optional branch prompt belongs to the creature's controller,
  accepts it, and checks hand +1 / library −1.
- Hardest: **Aven Fisher** — the largest body and cost, the only one whose Oracle text carries the
  Flying reminder parenthetical. Its canary asserts the printed Flying is active, the 2/2 body, and
  that the optional accept draws exactly one.
- Every later loop also asserts the **decline** path (hand and library unchanged, no parked
  resolution) and the **negative** path (exiling the creature does not draw).

## Focused evidence

- Intended red, family 02: `oculus.ron` held out under `build/campaign/queue-v93/held/`, run with
  `build/campaign/queue-v92/run-q92.sh "red-q93-dies" test -p tricerules-core --test scenario
  q93_dies_canary`. Result `FAILED. 0 passed; 1 failed` with
  `cast the creature: MissingCard("oculus")`. Log:
  `build/verification-logs/20261128-151551-261-red-q93-dies.log`.
- Focused green (5 family-02 tests): `PASS [green-q93-f2] exit 0`. Log:
  `build/verification-logs/20261128-153142-121-green-q93-f2.log`. Those five bodies are unchanged
  since then; the post-fix all-green run
  `build/verification-logs/20261128-183408-547-green-q93-final.log` (16 passed) re-covers them on
  the final bytes.
- Focused green for all q93 scenario tests on the final bytes (16 tests):
  `PASS [green-q93-final] exit 0`. Log:
  `build/verification-logs/20261128-183408-547-green-q93-final.log`.

## Metadata refresh

One batch-wide `scripts/update-card-data.ps1 -Mode Refresh`. The diff adds exactly nine
`oracle_fingerprints.tsv` rows (three for this family) and flips exactly nine `CARDS.md` boxes
(three for this family), with no unrelated drift.

## Batch gate

`build/campaign/run-final-gate.sh` (`scripts/verify.ps1 -Side Rust -CardData`) ran once for the
whole batch on the final reviewed bytes: gate `verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8`, **Status Pass, ExitCode 0**
(`build/verification-logs/verify-2f3029de-10c6-4ffd-932e-7890cd4aeeb8/summary.json`). It covers the verification environment, `git diff
--check`, the CardData check against `build/campaign/source/cards-validation.xml`, the card-data
dependency boundary, Rust formatting for all five packages, `cargo clippy --all-targets -- -D
warnings`, and the full Rust test suite. All 21 queue-v93 test instances are observed passing with
zero failures in `20261128-211955-194-Rust-tests.log`.

Delivered as commit `5b2ddb2d8` and pushed to `origin/card-campaign`; the remote SHA was
verified by `git fetch` and `git rev-parse` as `5b2ddb2d856f8c9ec54ad39a8b872cb86d19ff22`.
