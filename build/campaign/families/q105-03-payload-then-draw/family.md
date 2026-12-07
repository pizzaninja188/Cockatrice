# queue-v105 family 03 — payload then draw

Five spells whose shared typed composition is a shipped targeting payload at effect index 0 followed
by `Draw(count: 1)` at index 1, with the targeting group naming only effect 0.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-payload-then-draw |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v105/` |
| Batch gate | **`verify-e0670cd1-5cc8-4110-bc7e-8bfce4c2ff4a` PASS (exit 0)** on the frozen r3 tree, covering 01-modal-restricted-destroy, 02-colorless-land-riders and 03-payload-then-draw (one consolidated gate for the batch, 12 cards) |
| Status | **verified** — independent review approved (see the review section), batch gate exit 0, pushed at `32d7f046d` (remote `32d7f046d92eba7f75c43d4d9333aaa513df0b99`) |

## Cards

| Card | Oracle ID | Cost | Type | Payload |
|---|---|---|---|---|
| Healing Hands | `3cc48835-3ac0-4774-b380-f9b21d2dc974` | `{2}{W}` | Sorcery | Target player gains 4 life |
| Recover | `f4361602-63da-430b-adbb-36d74e987aa6` | `{2}{B}` | Sorcery | Return target creature card from your graveyard to your hand |
| Leave in the Dust | `7bb843b6-c55b-4796-b1a7-2fff7b05c276` | `{3}{U}` | Instant | Return target nonland permanent to its owner's hand |
| True Love's Kiss | `9506aba2-5e1d-48c5-ace8-4beb824ad8af` | `{2}{W}{W}` | Instant | Exile target artifact or enchantment |
| Urborg Uprising | `882d3be7-1c0f-4d2b-8f2e-32369488ef82` | `{4}{B}` | Sorcery | Return up to two target creature cards from your graveyard to your hand |

## Source and rulings

Exact pinned source JSON under `build/campaign/queue-v105/families/03-payload-then-draw/source/`,
joined by Oracle ID, and the pinned rulings under `.../rulings/`. Ruling counts: **0 / 0 / 1 / 1 / 2**
(four comments total, across **three** cards).

1. **Leave in the Dust 2017-02-09:** *"If the target permanent becomes an illegal target, Leave in the
   Dust doesn't resolve and none of its effects happen. You won't draw a card."* — **EXERCISED** by
   `q105_payload_then_draw_canary_leave_in_the_dust_skips_the_draw_when_the_target_leaves`, which
   removes the chosen permanent while the spell is on the stack and requires the hand and library
   sizes unchanged (apart from the spell leaving the hand).
2. **True Love's Kiss 2019-10-04:** *"If the target artifact or enchantment is an illegal target by
   the time True Love's Kiss tries to resolve, the spell won't resolve. You won't draw a card."* —
   **EXERCISED** by
   `q105_payload_then_draw_canary_true_loves_kiss_skips_the_draw_when_the_target_leaves`, the family's
   hardest canary.

3. **Urborg Uprising 2022-12-08 ruling 1:** *"If you chose at least one target and all targets are
   illegal as Urborg Uprising tries to resolve, the spell won't resolve and you won't draw a card."*
   — **EXERCISED** by
   `q105_payload_then_draw_urborg_uprising_skips_the_draw_when_every_chosen_target_is_illegal`, which
   chooses one target, makes that target stale while the spell is on the stack, and requires the
   library unchanged (the hand only loses the spell that left the stack). Removing the test's intervening removal flips it to red (probe run).
4. **Urborg Uprising 2022-12-08 ruling 2:** *"You can cast Urborg Uprising with no targets if you
   want to only draw a card."* — **EXERCISED** by
   `q105_payload_then_draw_urborg_uprising_accepts_zero_or_one_target_and_still_draws` (zero-target
   cast resolves and draws) and by
   `q105_payload_then_draw_urborg_uprising_returns_its_chosen_target_of_two_available` (the one-target path).

The remaining two cards (Healing Hands, Recover) have no pinned ruling; their printed text is the
governing source.

## The stable typed shape

`spell_effect: [<shipped targeting payload>, Draw(count: 1)]` with
`targeting: Some((groups: [(min, max, effect_indices: [0])]))`. This is exactly Eject's shipped
`ReturnToOwnersHand + Draw` composition, generalised to five different payloads:

- `TargetPlayerGainsLife` (Soothing Balm, Heroes' Reunion, Sylvan Bounty);
- `MoveGraveyardCards(destination: Hand)` one-target (Raise Dead, Morgue Theft) and up-to-two
  (Soul Salvage, Morbid Plunder);
- `ReturnToOwnersHand` nonland (Void Snare);
- `Exile` artifact-or-enchantment (Revoke Existence).

## Why the two graveyard returns are kept apart

Recover prints exactly one target and Urborg Uprising prints "up to two". The normalized Oracle text
differs only in the count, so grouping on text alone would merge them. The registry test
`q105_payload_then_draw_distinguishes_the_two_graveyard_returns` pins `(1, 1)` against `(0, 2)`, so a
future flattening fails.

## Why this is not the 15-member `draw a card.` core

The v105 `subset_cohorts.py` scan groups 15 ready cards on the bare `draw a card.` line. That line is
the shared *rider*, not the composition: within the 15, the other line spans damage, counter-spell,
bounce, lifegain, regeneration, mass destroy and library return. This family additionally fixes the
composition — a single targeting group at effect index 0 and the draw at index 1 — and admits only
members whose payload shares the stale-target rule that makes the draw conditional on the payload
resolving.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Healing Hands | Soothing Balm target-player lifegain; Divination draw | The target is a player, not a permanent | `q105_payload_then_draw_canary_healing_hands_gains_four_then_draws` |
| Recover | Raise Dead creature-card return; Divination draw | Exactly one target, not up to one | `q105_payload_then_draw_each_member_performs_its_printed_payload`, `q105_payload_then_draw_recover_rejects_a_noncreature_graveyard_card` |
| Leave in the Dust | Void Snare nonland bounce; Divination draw | Pinned stale-target ruling suppresses the draw | `q105_payload_then_draw_canary_leave_in_the_dust_skips_the_draw_when_the_target_leaves`, `q105_payload_then_draw_leave_in_the_dust_rejects_a_land` |
| True Love's Kiss | Revoke Existence artifact-or-enchantment exile; Divination draw | Pinned stale-target ruling suppresses the draw | `q105_payload_then_draw_canary_true_loves_kiss_skips_the_draw_when_the_target_leaves` |
| Urborg Uprising | Soul Salvage up-to-two return; Divination draw | `min: 0` means the spell resolves and draws with no target | `q105_payload_then_draw_urborg_uprising_accepts_zero_or_one_target_and_still_draws` |

Reused evidence: the Eject payload-plus-draw review, the Divination draw payload, the Soothing Balm
targeted-lifegain review, the Raise Dead / Soul Salvage graveyard-return review, the Void Snare
nonland bounce review, and the Revoke Existence exile review. Each new card still executes its own
actual-card scenario.

Gaps: none. No new typed contract; no engine, protobuf, relay or client file changed.

## Canaries and ordering

- Simplest: **Healing Hands** — one player target, one printed life amount, one draw.
- Hardest: **True Love's Kiss** — a two-type exile target whose staleness suppresses the draw, with
  the pinned ruling naming exactly that.

## Intended red, then green

The family-03 scenarios were red first on `MissingCard` for all five cards before their RONs existed.
After the RONs landed, the remaining reds were test-fixture errors (hand/library baselines taken
before the card was injected, and a two-target vector built as a vector of vectors); each was
corrected and the file went green.

## Tests

- `tricerules-core/tests/scenario/q105_batch_c.rs` — **11 tests: 10 actual-card scenarios plus one definition-level composition check**, green.
- `tricerules-cards/tests/q105_batch.rs` (module `mechanic_registry::q105_batch`) — the shared
  three-family registry file; family 03 owns eight of its 20 tests.
- Focused run: `cargo test -p tricerules-core --test scenario q105_batch_c` (11 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q105` (20 tests across all three
  families), both green.

Scenario coverage: both canaries, every member's payload, both Urborg Uprising optional-target
rulings (zero-target draw and one-chosen-target suppression), the noncreature graveyard-card
rejection, the land rejection, both effects completing with distinct objects, and the printed mana
value and two-effect composition.

Printed order is pinned structurally (the draw is `spell_effect[1]`) rather than observed at runtime:
Recover's two effects touch disjoint zones, so a reordering would leave every runtime assertion
identical. The earlier scenario name claiming to observe order was renamed
`q105_payload_then_draw_both_effects_complete_with_distinct_objects` and the record says so.

## Presentation

- Each card's line 1 → `/faces/0/spell_effect/0` plus `/faces/0/targeting`; line 2 →
  `/faces/0/spell_effect/1`.
- The maps name the payload symbol and the `Draw` effect separately, so a merged single-effect
  implementation would leave a dangling map path.

All five maps resolve every `typed_paths` entry; `check-card-evidence.ps1` passes on the final bytes.

## Fingerprints

All five cards were added by the single v105 refresh. That refresh added twelve fingerprint rows
across the whole three-family batch, five of which are this family's, plus the twelve `CARDS.md`
flips, with no unrelated drift.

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
