# queue-v102 family 01 — devoid exile

Three spells whose shared typed entry is the face-level devoid characteristic-defining ability, each
with a different shipped exile or damage payload.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-devoid-exile |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v102/` |
| Status | **verified: round-1 fixes applied, round-2 review approved, consolidated batch gate exit 0** |
| Batch gate | **`verify-e026ccf0-3269-4493-a8d9-b662b3cdd392` PASS (exit 0)** on the unchanged reviewed tree, covering 01-devoid-exile, 02-raid-counters and 03-sac-cost-removal (one gate for the batch) |

## Cards

| Card | Oracle ID | Cost | Type | Payload |
|---|---|---|---|---|
| Complete Disregard | `b0bd842c-d518-42b3-850c-22a70f7f1436` | `{2}{B}` | Instant | Exile target creature with power 3 or less |
| Oblivion Strike | `ad3564f5-11f7-456b-8881-4db00a18a2ed` | `{3}{B}` | Sorcery | Exile target creature |
| Fanged Flames | `46515251-2172-4b0a-81ac-4c0120b73360` | `{1}{R}` | Sorcery | 4 damage to target creature or planeswalker; exile it instead if it would die this turn |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v102/families/01-devoid-exile/source/`, joined
by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: 5 / 0 / 6.

1. **All three 2015-08-25 / 2024-06-07 devoid comments:** *"A card with devoid is just colorless. It's
   not colorless and the colors of mana in its mana cost"*, *"Devoid works in all zones"*, and the
   Commander note restating CR 903.4. **EXERCISED** by
   `q102_devoid_exile_cards_are_colorless_but_keep_their_color_identity`, which asserts empty
   `face.colors()` and the printed pip still yielding the color identity, on all three cards.
2. **Fanged Flames 2024-06-07:** *"The replacement effect of Fanged Flames will exile the target
   creature or planeswalker if it would die this turn for any reason, not just due to lethal damage."*
   — **EXERCISED** by
   `q102_devoid_exile_canary_hardest_fanged_flames_exiles_a_creature_that_dies_to_its_own_trigger`,
   which damages a 6/6 for 4 (not lethal) and then destroys it with Murder; it must land in exile.
3. **Fanged Flames 2024-06-07:** *"If a card loses devoid, it will still be colorless …"* and
   *"Other cards and abilities can give a card with devoid color …"* — **NOT EXERCISED:** no family
   scenario removes abilities or applies a color-changing effect; both are layer interactions owned
   by the shared CDA pipeline.
4. **Complete Disregard 2015-08-25 frame comment** — **N/A:** presentation note, no rules content.
5. **Oblivion Strike has no pinned ruling.** That absence was read from the pinned rulings file
   rather than assumed; the file exists and is empty for that Oracle ID.

## The stable typed shape

One `CharacteristicDefiningAbility::Devoid` at `/faces/0/characteristic_defining_abilities/0`, which
Reality Hemorrhage, From Beyond and Emrakul's Messenger already ship. The payload is a per-card
parameter.

## Why this is a composition and not a keyword list

Devoid is not a `Keyword` in this model; it is a face CDA. The three payloads are three distinct
typed shapes — filtered exile, unfiltered exile, and a two-entry damage-plus-replacement pair — and
the registry test asserts that distribution (one power-filtered member, one bare member, one
damage member), so a future change that collapsed the family would fail.

## Canaries

- **Simplest: Complete Disregard.** One target, one filter, one entry.
- **Hardest: Fanged Flames.** Two entries bound to one shared target group, plus a turn-scoped
  replacement that must survive a separate destruction effect.

## Intended red, then green

The eight family-01 scenarios were green, then these family-01 mutations were applied one at a time,
observed failing for the intended reason, and restored. The review round then fixed a genuinely
vacuous stale-target test (a bare state splice left the target receipt current); with the engine's
`fizzle` branch disabled as a probe, that corrected test now fails on the required fizzle log, so it
is no longer satisfiable by a silent no-op. The logs for these runs were printed to the session, not
retained as files.

| Mutation | Observed red |
|---|---|
| Complete Disregard: power filter `AtMost(3) → AtMost(2)` | `the printed power-3-or-less creature is exiled` |
| Fanged Flames: `DamageTarget` amount `4 → 5` | `the printed four damage is marked` (left 5, right 4) |
| Fanged Flames: remove `ExileIfWouldDieThisTurn` | registry rejects the group/effect mismatch |
| Engine probe: disable the CR 608.2b fizzle branch | `Oblivion Strike must fizzle rather than resolve` |

## Tests

- `tricerules-core/tests/scenario/q102_batch_a.rs` — 8 actual-card scenarios.
- `tricerules-cards/tests/q102_batch_a.rs` — 2 registry tests.
- Focused run: `cargo test -p tricerules-core --test scenario q102_` (21 tests across the batch) and
  `cargo test -p tricerules-cards --test mechanic_registry q102_` (6 tests), both green after the
  round-1 fixes, and all 27 re-run green inside the batch gate log (`verify-e026ccf0-3269-4493-a8d9-b662b3cdd392`).
- Family tests: 8 scenario + 2 registry.

Scenario coverage: the Complete Disregard canary (exiles a power-3 creature), the Fanged Flames
canary (marks four and the replacement exiles a creature destroyed later in the turn), every member's
exile and no-graveyard assertion, the power-4 rejection, the unfiltered Oblivion Strike leg on a
power-8 creature, the creature-or-planeswalker leg (four loyalty removed, player rejected), the
colorless-but-colored-identity assertion on all members, and the stale-target no-refund path.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- Complete Disregard line 1 → `/faces/0/characteristic_defining_abilities/0`, line 2 →
  `/faces/0/spell_effect/0` and `/faces/0/targeting`;
- Oblivion Strike the same two-line shape with the unfiltered exile;
- Fanged Flames line 1 → the CDA, line 2 → `/faces/0/spell_effect/0`, `/faces/0/spell_effect/1`
  and `/faces/0/targeting`.

## Evidence and limitations

- Fingerprints: three family rows added to `presentation/oracle_fingerprints.tsv` (nine rows in the
  batch diff); the diff was reviewed and contains no unrelated drift.
- `scripts/check-card-evidence.ps1` PASS with the family's three maps executable.
- No engine file was touched, so no blocker applies.
- N/A: no token, no copy effect, no face-down state, no mana provenance.
- **NOT EXERCISED:** the two layer-interaction devoid rulings in item 3 above.
- The stale-target scenario now removes the target with `move_permanent_to_graveyard` (which bumps
  its zone-change generation) and asserts the engine's own `fizzles (no legal targets)` log, a live
  bystander that must stay untouched, and the already-spent mana pool. Round 1 initially accepted a
  bare state splice whose assertions would have passed under a silent no-op; that was fixed.
