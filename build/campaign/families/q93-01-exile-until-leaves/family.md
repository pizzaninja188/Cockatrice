# 01-exile-until-leaves — three linked-exile enchantments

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

Each card prints one static line and exactly one
`When this enchantment enters, exile target nonland permanent an opponent controls until this
enchantment leaves the battlefield.` trigger. The payload is the shipped
`ExileUntilSourceLeaves(target: (kind: AnyPermanent, controller: Opponent,
excluded_permanent_types: [Land]))` that **Hieromancer's Cage**, **Banishing Light**, **Borrowed
Time** and **Memory Trap** carry, under `TriggerCondition::WhenSelfEntersBattlefield`.

| Card | Oracle ID | Card cost | Static line | Rulings |
|---|---|---|---|---|
| Conclave Tribunal | `e938ee4c-d5df-4d93-bd61-9e518fb1dc30` | `{3}{W}` | Convoke | 9 |
| Seal from Existence | `72c4c682-df97-4408-997b-e849f54aba39` | `{1}{W}{W}` | Ward {3} | 5 |
| Cast Out | `f90b00f6-36e0-4988-9409-57297483a952` | `{3}{W}` | Flash; Cycling {W} | 5 |

The three riders each already ship and were verified in the card model and in authored data:

- **Convoke** is `keywords: [Convoke]`. The engine reads `face.keywords.contains(&Keyword::Convoke)`
  in `casting.rs:1826`, `legal_actions.rs` (four call sites) and `action_availability.rs:581`, so a
  convoke spell is castable without printed mana. Authored carriers include **Arboretum Elemental**,
  **Gather Courage** and **Unexpected Assistance**.
- **Ward {3}** is the `WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller:
  Opponent)` trigger with `Perform(CounterTriggeringStackObjectUnlessPays(cost: Mana("{3}")))`,
  byte-for-byte the program **Rimeshield Frost Giant** carries, and on an `Enchantment` body exactly
  as **Trapped in the Screen** does.
- **Flash + Cycling {W}** is `Keyword::Flash` plus a `source_zone: Hand` activated ability with
  `costs: [Mana("{W}"), DiscardSelf]` and `effect: [Draw(count: 1)]` — the same hand-zone shape
  **Ominous Seas** ships on an `Enchantment` body and **Angel of the God-Pharaoh** on a creature.

## Exact Oracle text (pinned bulk)

- Conclave Tribunal — `Convoke (…)` / `When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.`
- Seal from Existence — `Ward {3} (…)` / `When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.`
- Cast Out — `Flash` / `When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.` / `Cycling {W} ({W}, Discard this card: Draw a card.)`

All three are Commander-legal, normal layout, single-face, uniquely named in both pins,
identical on the `prepare.py` identity tuple (mana cost, type line, power, toughness, Oracle text) in both pins, present in `build/campaign/source/cards-validation.xml`, absent
from the live registry, review maps and `partial-cards.tsv`, unchecked in `CARDS.md` at admission
(the refresh flipped all three to `[x]`), and absent from `blocked.tsv` and `queue-exclusions.txt`.
See `build/campaign/queue-v93/revalidation.tsv`.

## Pinned rulings

**Conclave Tribunal** (2018-10-05, 2024-01-12): auras on the exiled permanent go to the graveyard,
equipment becomes unattached, counters cease to exist and the returned card is a new object with no
connection to the exiled one; an exiled token ceases to exist and does not return; if the Tribunal
leaves before its trigger resolves, the target is **not** exiled. Convoke applies after the total
cost is calculated, does not change the mana cost or mana value, and tapping an attacking or
blocking creature to convoke does not stop it attacking or blocking.

**Seal from Existence** (2023-04-14): the ability creates **two one-shot effects** — exile on
resolution and return immediately after the source leaves; the return is **not** a stack ability,
so it does not cease to exist when its owner leaves a multiplayer game. Same aura/equipment/counter
and token consequences as above; a source that left first never exiles.

**Cast Out** (2017-04-18): the exiled card returns **immediately** after Cast Out leaves, with
nothing in between, including state-based actions. Same token and source-left-first consequences.

The core linked-exile behaviours (exile, return, reject land and own permanent, source-left-first,
stale target) are already asserted by the Hieromancer's Cage family scenarios this cohort copies.
The aura/equipment/counter and exiled-token consequences are asserted at the shared primitive by
`issue_109_temporary_exile.rs` and `deck_coverage_all_is_dust.rs`; the multiplayer owner-leaves
ruling rides the same one-shot return contract. No new semantic contract is introduced.

## Copy-from and differences

Copy `hieromancers_cage` for the trigger and `banishing_light` for the minimal form. Differences:
three different static lines (convoke, ward {3}, flash + cycling), and Cast Out's third printed line
is a hand-zone activated ability rather than a keyword. Seal from Existence is the only two-trigger
body (ward + entry), and Cast Out the only one with an activated ability.

## Rules evidence

CR 603.6a (entry trigger), CR 115.1 (target chosen at cast), CR 610.3 (linked one-shot exile and
return), CR 608.2b (a trigger whose only target is illegal is removed), CR 400.7 (the returned card
is a new object), CR 702.51a-c (convoke), CR 702.21a-c (ward), CR 118.12/118.12a (optional payment
on resolution), CR 702.8a (flash), CR 702.29a-b (cycling as a hand-zone activated ability) and
CR 121.1 (draw).

## Semantic evidence

- `scenario q93_batch_a::q93_exile_canary_simplest_conclave_tribunal_exiles_and_returns`
- `scenario q93_batch_a::q93_exile_canary_hardest_cast_out_flash_and_cycling`
- `scenario q93_batch_a::q93_exile_canary_seal_from_existence_ward_three_taxes_an_opponent_spell`
- `scenario q93_batch_a::q93_exile_cards_exile_and_return_the_chosen_permanent`
- `scenario q93_batch_a::q93_exile_cards_reject_land_and_own_permanent_targets`
- `scenario q93_batch_a::q93_exile_cards_do_not_exile_when_the_source_left_before_the_trigger`
- `scenario q93_batch_a::q93_exile_cards_fizzle_when_the_target_left_before_the_trigger`
- `mechanic_registry::q93_batch_a::q93_exile_until_leaves_maps_definitions`
- `mechanic_registry::q93_batch_a::q93_exile_until_leaves_riders_are_the_printed_ones` (pins the printed Ward `{3}` cost, Convoke, Flash and the cycling ability)
- `mechanic_registry::q93_batch_a::q93_batch_fingerprints_match_the_pinned_oracle_text`

## Canaries

- Simplest: **Conclave Tribunal** — one static line (convoke), no timing restriction, no hand-zone
  ability. Its canary casts it for exactly `{3}{W}` (asserting the pool is fully consumed without
  using convoke), chooses the opponent's creature, asserts the exile, the bystander is untouched,
  then moves the source to the graveyard and asserts the return with a **new** zone-change
  generation, under its **owner's** control.
- Hardest: **Cast Out** — flash timing plus the hand-zone `Cycling {W}` line. Its canary **ends the
  controller's turn**, reaches the opponent's main phase, and casts Cast Out there once the active
  player passes priority, which a sorcery-speed enchantment could not do; it then resolves the entry
  trigger and asserts the exile. The same test then activates cycling from hand for exactly `{W}`,
  asserting the card is discarded, the hand count is unchanged and the library shrank by one.
- **Immediate return** is asserted by `q93_exile_cards_exile_and_return_the_chosen_permanent` for all
  three: after the source moves to the graveyard, the exiled card is asserted back on the battlefield
  **before** any priority round runs, which distinguishes the CR 610.3 one-shot return from a
  triggered return that would need the stack to resolve.
- **Seal from Existence** has its own third canary for Ward {3}: the opponent casts **Naturalize**
  (a destroy-artifact-or-enchantment instant) at the warded enchantment, then declines the {3}
  payment, and the test asserts the enchantment is still on the battlefield and the stack is empty.

## Focused evidence

- Intended red, family 01: `conclave_tribunal.ron` held out under `build/campaign/queue-v93/held/`,
  run with `build/campaign/queue-v92/run-q92.sh "red-q93-canary" test -p tricerules-core --test
  scenario q93_exile_canary`. Result `FAILED. 0 passed; 1 failed` with
  `cast the linked-exile enchantment: MissingCard("conclave_tribunal")`. Log:
  `build/verification-logs/20261128-144652-353-red-q93-canary.log`.
  (Three earlier attempts in the same minute failed before the test ran — a source format-string
  compile error, an incomplete build, and one linker failure from corrupted incremental artifacts.
  `target/debug/incremental/scenario-*` was removed, the source error was fixed, and the retry
  produced the intended `MissingCard` red. Those are build-recovery logs, not intended red.)
- Focused green (Seal retry, 1 test): `PASS [green-q93-f1] exit 0`. Log:
  `build/verification-logs/20261128-151348-018-green-q93-f1.log`.
- Focused green for all q93 scenario tests on the final bytes (16 tests):
  `PASS [green-q93-final] exit 0`. Log:
  `build/verification-logs/20261128-183408-547-green-q93-final.log`.
- Review round 1 returned three blocking evidence defects in this family; all three were fixed and
  re-proved:
  - the printed Ward `{3}` cost was unasserted — it is now pinned exactly in
    `q93_exile_until_leaves_riders_are_the_printed_ones` against
    `SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost: ResolutionCost::Mana({3}) }`,
    matching the shipped Rimeshield Frost Giant assertion. Green:
    `build/verification-logs/20261128-181251-748-green-q93-ward3.log`.
  - the Cast Out canary claimed an "immediate return" it never performed, and the shared return loop
    passed a priority round before asserting — so a wrongly-triggered return would also have passed.
    The canary now really casts at flash timing, and the loop asserts the return **before** any
    priority round. Green: `build/verification-logs/20261128-181352-232-green-q93-immediate.log` and
    `build/verification-logs/20261128-182311-432-green-q93-flash.log`.
  - the review maps misstated coverage (a "convoke keyword" claim on a canary that never checked it,
    a "flash keyword" claim on a canary that never cast at flash timing, and a Ward line with no
    fixture). The maps are corrected and `check-card-evidence.ps1 -Preparation` passes over all 3596
    maps.
- Registry green after the Ward fix: `PASS [green-q93-ward3] exit 0`. Log:
  `build/verification-logs/20261128-181251-748-green-q93-ward3.log`.

## Metadata refresh

`scripts/update-card-data.ps1 -Mode Refresh` ran once over the batch. The diff adds exactly nine
`oracle_fingerprints.tsv` rows (three for this family) and flips exactly nine `CARDS.md` boxes
(three for this family), with no unrelated fingerprint or checklist drift. See
`build/campaign/queue-v93/selection.md`.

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
