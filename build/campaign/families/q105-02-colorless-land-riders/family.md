# queue-v105 family 02 — colorless land riders

Four lands whose shared typed entry is the reviewed `{T}: Add {C}.` colorless mana ability, each with
one printed rider in a different zone or with a different cost.

## Delivery summary

| Item | Value |
|---|---|
| Family | 02-colorless-land-riders |
| Cards | 4 |
| Band | simple cohort (3–10) |
| Queue | `build/campaign/queue-v105/` |
| Batch gate | **`verify-e0670cd1-5cc8-4110-bc7e-8bfce4c2ff4a` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-restricted-destroy, 02-colorless-land-riders and 03-payload-then-draw (one consolidated gate for the batch, 12 cards) |
| Status | **verified** — independent review approved (see the review section), batch gate exit 0, pushed at `32d7f046d` (remote `32d7f046d92eba7f75c43d4d9333aaa513df0b99`) |

## Cards

| Card | Oracle ID | Type line | Rider |
|---|---|---|---|
| Archaeological Dig | `cf438848-da86-4db6-b3b8-4dd8570be3b8` | Land | `{T}, Sacrifice this land: Add one mana of any color.` |
| Blasted Landscape | `9c8007ac-4b3d-4444-93e9-f583185e5d81` | Land | Cycling `{2}` |
| Holdout Settlement | `e6b77545-de5c-4f4a-b7ea-83498fb33ba8` | Land | `{T}, Tap an untapped creature you control: Add one mana of any color.` |
| Survivors' Encampment | `152e7e91-4eda-4e72-a9fb-bd5cb2e68239` | Land — Desert | `{T}, Tap an untapped creature you control: Add one mana of any color.` |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v105/families/02-colorless-land-riders/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 1 / 1 / 2**
(four comments total).

1. **Blasted Landscape 2008-10-01:** *"Cycling is an activated ability. Effects that interact with
   activated abilities (such as Stifle or Rings of Brighthearth) will interact with cycling. Effects
   that interact with spells (such as Remove Soul or Faerie Tauntings) will not."* — **EXERCISED** by
   `q105_colorless_lands_canary_blasted_landscape_cycles_as_an_ability_not_a_spell`, which requires
   the spell-cast count unchanged, the card in the graveyard as a paid cost, and exactly one
   activated ability on the stack.
2. **Holdout Settlement 2016-01-22:** *"To activate the last ability, you may tap any untapped
   creature you control, including one you haven't controlled continuously since the beginning of
   your most recent turn. (Note that tapping the creature doesn't use {T} [the tap symbol].)"* —
   **EXERCISED** by
   `q105_colorless_lands_canary_holdout_settlement_taps_a_creature_with_summoning_sickness`, which
   marks the fixture creature summoning-sick and requires the mana.
3. **Survivors' Encampment 2017-04-18:** *"Desert is a land subtype with no special meaning. It
   doesn't grant the land an intrinsic mana ability. Other cards may care about which lands are
   Deserts."* — **EXERCISED** in both halves. The subtype half is asserted at runtime by
   `q105_colorless_lands_desert_subtype_is_printed_but_grants_no_mana`, which reads the engine's
   derived `types` on the battlefield permanent (the test fails if the RON drops the subtype; that
   probe was run) and by the registry type-line assertion in
   `q105_colorless_lands_maps_definitions`. The no-intrinsic-mana half is asserted by the same test
   plus `q105_colorless_lands_each_member_produces_its_printed_colorless_mana`: the pool is zero
   before activation and exactly one colorless mana afterward.
4. **Survivors' Encampment 2017-07-14:** the same "any untapped creature you control" ruling as
   Holdout Settlement — **EXERCISED** for this card by the shared rider test
   `q105_colorless_lands_each_rider_produces_or_draws_its_printed_result`, because the two cards'
   second abilities are byte-identical and the canary exercises the shared typed cost.

Archaeological Dig has no pinned ruling; its printed text is the governing source.

## The stable typed shape

One battlefield activated ability with `costs: [Tap]` and
`effect: [ProduceMana(options: [(c: 1)])]`, the reviewed Saltcrusted Steppe / Talisman of Progress
colorless mana ability. Every rider is a separate shipped entry:

- `{T}, SacrificeSelf` plus five-color `ProduceMana` — the Timberland Ruins cycle (Abandoned Outpost,
  Ravaged Highlands, Bog Wreckage);
- a hand-zone `{2}` + `DiscardSelf` + `Draw(count: 1)` cycling ability — Lay Waste, Yoked Plowbeast;
- `{T}` plus `TapPermanents(ExactCount(1), (kind: Creature, controller: You), exclude_source: true)`
  and five-color `ProduceMana` — Loam Dryad, Saruli Caretaker, Springleaf Drum.

## Why the two tap-a-creature members are kept apart

Holdout Settlement and Survivors' Encampment print byte-identical second abilities. They are kept as
two definitions because the cards differ in name, type line (Survivors' Encampment prints the Desert
subtype) and Oracle ID, and the registry test asserts both exist rather than collapsing them into one
parameterised entry. The subtype claim is separately pinned by the register test, so a future merge
that dropped the subtype would fail.

## Why Archaeological Dig has no enters-tapped line

The family's shared entry is the mana ability, not the entry replacement. Archaeological Dig is the
only member with no "enters tapped" line, and its map therefore has no `EntersTapped` reference. The
registry test asserts no card in the family carries an unprinted static ability.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Archaeological Dig | Saltcrusted Steppe `{T}: Add {C}`; Abandoned Outpost sacrifice-for-any-color | No enters-tapped line; the sacrifice rider is the second ability | `q105_colorless_lands_each_rider_produces_or_draws_its_printed_result` |
| Blasted Landscape | Saltcrusted Steppe `{T}: Add {C}`; Lay Waste cycling | The rider is a hand-zone ability, not a battlefield one | `q105_colorless_lands_canary_blasted_landscape_cycles_as_an_ability_not_a_spell` |
| Holdout Settlement | Saltcrusted Steppe `{T}: Add {C}`; Loam Dryad tap-a-creature any-color | Two battlefield abilities with different payments | `q105_colorless_lands_canary_holdout_settlement_taps_a_creature_with_summoning_sickness`, `q105_colorless_lands_second_ability_rejects_an_illegal_creature_payment` |
| Survivors' Encampment | Holdout Settlement's exact bytes; Desert subtype | Same rider, plus a land subtype | `q105_colorless_lands_desert_subtype_is_printed_but_grants_no_mana` |

Reused evidence: the Saltcrusted Steppe / Talisman of Progress colorless-mana review, the Timberland
Ruins cycle sacrifice review, the Lay Waste / Yoked Plowbeast cycling review, the Loam Dryad /
Saruli Caretaker / Springleaf Drum tap-a-creature review, and the `issue_317` Springleaf Drum cost
test. Each new card still executes its own actual-card scenario.

Gaps: none. No new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Blasted Landscape** — one mana ability and one hand-zone cycling rider, both fully
  observable from hand/library/graveyard sizes.
- Hardest: **Holdout Settlement** — an additional creature-tap cost that must accept a creature not
  controlled since the turn began, paid through the typed cost-selection path.

## Intended red, then green

The family-02 scenarios were red first (`MissingCard` for all four cards before their RONs existed,
then a RON parse failure while `leave_in_the_dust` had a malformed filter, which is a separate
family's file). After the RONs landed, the remaining reds were fixture errors in the test itself
(wrong mana-option index, a hand-zone activation index, and a hand-size baseline taken before
injection); each was corrected against the printed values and the file went green.

## Tests

- `tricerules-core/tests/scenario/q105_batch_b.rs` — **7 actual-card scenarios**, green.
- `tricerules-cards/tests/q105_batch.rs` (module `mechanic_registry::q105_batch`) — the shared
  three-family registry file. Family 02 owns four dedicated tests
  (`q105_colorless_lands_maps_definitions`, `q105_colorless_lands_share_the_printed_colorless_mana_ability`,
  `q105_colorless_lands_each_rider_is_the_printed_one`,
  `q105_colorless_lands_desert_subtype_is_carried_but_adds_no_ability`) plus the shared batch guards
  (fingerprints, single-face, color identity, no-unmodelled-extra).
- Focused run: `cargo test -p tricerules-core --test scenario q105_batch_b` (7 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q105` (20 tests across all three
  families), both green.

Scenario coverage: both canaries, each member's printed colorless mana, each member's rider, the
illegal-creature-payment rejection for both tap-a-creature lands, the mana ability not using the
stack, and the Desert subtype carried at runtime while granting no mana.

The rejection test announces a real tap selection for each negative case, because a command with no
cost selection is rejected before the candidate filter is consulted: asserting only `.is_err()` on an
empty selection would pass even if the `controller`/`exclude_source` filter were deleted. Each
negative names a candidate the printed filter must reject (a tapped own creature, an untapped
opposing creature, the source itself) and a positive control proves the same command shape succeeds
with a legal own creature. The tap and opposing negatives were probed by making the announced
creature legal, which flips the assertion to red.

## Presentation

- Each card's line 1 → `/faces/0/activated_abilities/0`; line 2 → `/faces/0/activated_abilities/1`.
- The tap-a-creature maps name the `TapPermanents` cost and its `ObjectPaymentConstraint::ExactCount`.
- The two "any color" riders name the five-color `ProduceMana` option set.

All four maps resolve every `typed_paths` entry; `check-card-evidence.ps1` passes on the final bytes.

## Fingerprints

All four cards were added by the single v105 refresh. The fingerprint diff was exactly these four
rows plus the twelve `CARDS.md` flips, with no unrelated drift.

## Review rounds and accepted nits

- **Round 1** (frozen `manifest-r1.json`, product digest `9a99bf61…`): family 02 returned three
  findings, two blocking — a vacuous no-cost-selection rejection test and a misattributed Desert
  subtype ruling. Family 03 returned two blocking findings — Urborg Uprising's two pinned
  2022-12-08 rulings were undispositioned, and the print-order test could not observe order. Family
  01's reviewer failed at transport level twice (a context-length error, not a content verdict).
- **Round 2** (frozen `manifest-r2.json`, product digest `d9347353…`): families 02 and 03 both
  **approved**. Family 01's reviewer failed at transport level again.
- **Round 3** (`manifest-r3.json`): family 01 reviewed in full on the final bundle and **approved**.
  The reviewers' remaining findings were evidence-only — a stale canary message and duplicate
  resolve, a mis-named regeneration test, a CR 609.3 attribution, a dedicated-test count, a covers
  text overclaim, and redundant fixture lines. All were fixed and recorded as **accepted
  evidence-only nits**; no third content round was opened.
