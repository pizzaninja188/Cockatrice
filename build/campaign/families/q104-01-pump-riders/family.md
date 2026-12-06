# queue-v104 family 01 — pump riders

Five creatures whose shared typed entry is the reviewed Sandstone Warrior self pump, each with
unrelated shipped riders.

## Delivery summary

| Item | Value |
|---|---|
| Family | 01-pump-riders |
| Cards | 5 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v104/` |
| Batch gate | **`verify-ce28bfcd-6acb-48f4-a482-e7e91186a436` PASS (exit 0)** on the frozen r3 tree, covering 01-pump-riders, 02-discard-additional and 03-etb-modal-choose-one (one consolidated gate for the batch, 11 cards); commit `a6f19d7e9`; remote `a6f19d7e99dbcf9c82841b50ff58f4edefaf75d0` |
| Status | **verified** — round-1 review fixes applied, round-2 delta review, batch gate exit 0, pushed |

## Cards

| Card | Oracle ID | Cost | Type | Body | Printed riders |
|---|---|---|---|---|---|
| Stone Kavu | `01565f61-a3c8-42ca-99f3-07cfc64034a2` | `{4}{G}` | Creature — Kavu | 3/3 | `{R}: +1/+0`, `{W}: +0/+1` |
| Pygmy Pyrosaur | `667c39bc-92d6-4fee-bced-95f0e1f21455` | `{1}{R}` | Creature — Lizard | 1/1 | "This creature can't block.", `{R}: +1/+0` |
| Chartooth Cougar | `717152c3-2082-49aa-9274-a1a6abe54b65` | `{5}{R}` | Creature — Cat Beast | 4/4 | `{R}: +1/+0`, Mountaincycling `{2}` |
| Tyrant of Kher Ridges | `e7c06af6-8d96-4bfa-8baf-9e80f741e8cb` | `{4}{R}{R}` | Creature — Dragon | 4/5 | Flying, ETB 4 damage to any target, `{R}: +1/+0` |
| Viashivan Dragon | `86fb1fc1-7784-4c94-a80c-21ad87e50fc4` | `{2}{R}{R}{G}{G}` | Creature — Dragon | 4/4 | Flying, `{R}: +1/+0`, `{G}: +0/+1` |

## Exact Oracle text (pinned bulk)

- Stone Kavu — `{R}: This creature gets +1/+0 until end of turn.` / `{W}: This creature gets +0/+1 until end of turn.`
- Pygmy Pyrosaur — `This creature can't block.` / `{R}: This creature gets +1/+0 until end of turn.`
- Chartooth Cougar — `{R}: This creature gets +1/+0 until end of turn.` / `Mountaincycling {2}` (reminder text dropped for this table; the definition does not copy it)
- Tyrant of Kher Ridges — `Flying` / `When this creature enters, it deals 4 damage to any target.` / `{R}: This creature gets +1/+0 until end of turn.`
- Viashivan Dragon — `Flying` / `{R}: This creature gets +1/+0 until end of turn.` / `{G}: This creature gets +0/+1 until end of turn.`

All five are Commander-legal, normal-layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv`, unchecked in `CARDS.md` at admission (the refresh flips all five to `[x]`), and
absent from `blocked.tsv` and `queue-exclusions.txt`. See `revalidation.tsv`.

## The stable typed shape

One or more battlefield activated abilities with `costs: [Mana("{R}")]` (or the printed `{W}`/`{G}`)
and `effect: [PumpTarget(power: 1, toughness: 0, subject: Source)]`, the reviewed Sandstone Warrior
ability. Every rider is a separate shipped entry.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Stone Kavu | Sandstone Warrior pump; Honor Guard `{W}` pump | Two different printed pumps on one body | `q104_pump_riders_each_card_has_exactly_its_printed_pump_activations`, `q104_pump_riders_each_printed_pump_applies_and_expires_at_cleanup` |
| Pygmy Pyrosaur | Sandstone Warrior pump; Hulking Cyclops `cant_block` static | One body with both the restriction and the pump | `q104_pump_riders_canary_pygmy_pyrosaur_pumps_itself_by_the_printed_amount`, `q104_pump_riders_cannot_block_restriction_is_source_only` |
| Chartooth Cougar | Sandstone Warrior pump; Hill Gigas hand-zone Mountaincycling | Two abilities in different source zones | `q104_pump_riders_canary_chartooth_cougar_cycles_for_a_mountain_without_drawing` and the three following pinned rulings |
| Tyrant of Kher Ridges | Nebula Dragon ETB any-target damage; Sandstone Warrior pump | The damage and the pump are independent entries | `q104_pump_riders_canary_tyrant_of_kher_ridges_damages_any_target_on_entry`, `q104_pump_riders_flying_bodies_are_evasive_and_still_pump` |
| Viashivan Dragon | Sandstone Warrior pump; Killer Bees/Honor Guard `{G}` pump | Two pumps with different printed colour costs | `q104_pump_riders_the_dragons_are_printed_as_two_separate_pumps`, the cleanup test |

Reused evidence: the Sandstone Warrior pump-shape review (q53 batch C), the Hulking Cyclops
restriction review (cant-block batch), the Mountaincycling scenarios in `issue_163` and `issue_300`,
and the Nebula Dragon any-target damage review. Each new card still executes its own actual-card scenario; no assertion was
copied without running against the new definition.

Gaps: none. No new typed contract; no engine, protobuf, relay or client file changed.

## Rulings

Chartooth Cougar carries four pinned 2009-02-01 Mountaincycling rulings, all exercised:

1. *"Mountaincycling is an activated ability. ... Effects that interact with spells ... will not."* —
   `q104_pump_riders_mountaincycling_is_not_a_spell_cast` asserts the spell-cast count is unchanged
   and exactly one activated ability is on the stack.
2. *"Mountaincycling is a form of cycling. Any ability that triggers on a card being cycled also
   triggers on Mountaincycling this card. Any ability that stops a cycling ability from being
   activated also stops Mountaincycling from being activated."* — the discard half is exercised: the
   cycle scenario asserts the card is discarded as the cost, not cast. The trigger-interaction half
   is NOT EXERCISED: no "when you cycle" trigger consumer is under test and this card prints none.
3. *"Unlike the normal cycling ability, Mountaincycling doesn't allow you to draw a card."* — the
   canary asserts the hand size is unchanged before and after the search when a Mountain is found.
4. *"You can choose to find any card with the Mountain land type, including nonbasic lands. You can
   also choose not to find a card, even if there is a Mountain card in your library."* —
   `q104_pump_riders_chartooth_cougar_finds_a_nonbasic_mountain` and
   `q104_pump_riders_chartooth_cougar_may_decline_an_available_mountain` exercise both halves.

The other four cards have no pinned ruling; their printed behaviour is the governing source. The
record narrows the Mountaincycling ruling 2 disposition to the discard half, which is the only half
this engine can observe without authoring a cycle-trigger consumer.

## Canaries and ordering

- Simplest: **Pygmy Pyrosaur** (one pump and one restriction, 1/1 so the +1/+0 is unambiguous).
- Hardest: **Tyrant of Kher Ridges** (entry trigger plus a pump, and the 4/5 body survives its own
  printed 4 damage, so the exact amount is observable).

## Intended red, then green

The family-01 scenarios were red first (`MissingCard` for the five cards on the unimplemented tree),
then green after the five RON files landed. After green, these mutations were applied one at a time,
observed failing for the intended reason, and restored byte-identically (md5 compared):

| Mutation | Observed red |
|---|---|
| Stone Kavu's `{W}: +0/+1` becomes `{R}: +1/+0` (collapse the two printed pumps) | `stone_kavu: pump 1 accumulates on the effective body` — left `(5,3)`, right `(4,4)` |
| Tyrant of Kher Ridges `DamageTarget` amount `4 → 3` | `exactly the printed 4 damage is marked (CR 120.3)` — left `3`, right `4` |

## Tests

- `tricerules-core/tests/scenario/q104_batch_a.rs` — **13 actual-card scenarios**.
- `tricerules-cards/tests/q104_batch_a.rs` — **8 registry tests** (18 with the batch-BC file).
- Focused run: `cargo test -p tricerules-core --test scenario q104_pump_riders` (13 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q104` (18 across batch A and BC), both
  green.

Scenario coverage: both canaries, the per-card pump count and printed costs, both pumps applying and
expiring, source-only non-targeting, exact-cost rejection, the published block restriction, the
Mountaincycling canary plus decline and nonbasic paths, the spells-cast invariant, and flying
enforcement beside a live pump.

## Presentation

Each card maps its printed lines in `authoring/review-maps/`:

- Stone Kavu lines 1–2 → `activated_abilities/0` and `/1`;
- Pygmy Pyrosaur line 1 → `static_abilities/0`, line 2 → `activated_abilities/0`;
- Chartooth Cougar line 1 → `activated_abilities/0`, line 2 → `activated_abilities/1`
  (`source_zone: Hand`);
- Tyrant of Kher Ridges lines 1–3 → `keywords`, `triggered_abilities/0`, `activated_abilities/0`;
- Viashivan Dragon lines 1–3 → `keywords`, `activated_abilities/0`, `activated_abilities/1`.

All five maps resolve every `typed_paths` entry; the batch re-runs `check-card-evidence.ps1` on the
final frozen bytes before the gate.

## Review rounds and accepted nits

- **Round 1** (frozen `manifest-r1.json`, product digest `57fa9768…`): family 03 returned
  `changes required` with three blocking findings — the freeze manifest pinned q103 records instead
  of the q104 ones, both family-03 RONs undercounted and omitted the pinned 2014-11-24 mode-choice
  ruling with wrong CR subrules, and the Hooded Assassin canary could not distinguish turn history
  from a live damage tally. Family 01 and 02 reviewers failed on a transport-level context error and
  were re-dispatched for the delta round.
- **Round 2** (frozen `manifest-r3.json`, product digest `8d5ec99d…`): all fixes verified. Remaining
  findings were evidence-only — CR subrule citations in test comments and records
  (`702.34d → 702.34a`, `115.1a → 115.1d`, `702.29a-d → 702.29a-c/702.29e-f`, `118.3 → 118.3a`,
  `700.2 → 700.2b`, `608.2 → 608.2c`), a tautological hand assertion, and canary wording. All were
  fixed and recorded as **accepted evidence-only nits** per campaign policy; no third review round
  was opened.
- Non-blocking nits also accepted: the Waste Away canary originally could not separate -5/-5 from
  -4/-4 (fixed: it now asserts a 3/6 becomes exactly 0/1); the self-discard test skips Waste Away
  because its required creature target makes the self-discard rejection unobservable there; the
  family-01 Commander test originally claimed color identity from the mana cost only (replaced with
  the whole-card `color_identity()` assertion, which includes the printed `{R}`/`{W}`/`{G}` pump
  symbols).

## Intended red probes (final)

Each probe was applied, observed failing for the intended reason, and restored byte-identically
(md5 compared). Engine source was restored and `git diff` on `tricerules-core/src/` is empty.

| Probe | Observed red |
|---|---|
| Stone Kavu's second pump `{W}: +0/+1 → {R}: +1/+0` | `stone_kavu: pump 1 accumulates on the effective body` (5,3) vs (4,4) |
| Tyrant entry damage `4 → 3` | `exactly the printed 4 damage is marked` (3 vs 4) |
| Wild Guess loses `additional_costs: [DiscardCard]` | `the printed discard cost is mandatory` |
| Electric Revelation loses `flashback_cost` | `Illegal("card has no flashback cost")` |
| Waste Away `-5/-5 → -4/-4` | `exactly the printed -5/-5 applies: 3/6 becomes 0/1` (0,2 vs 0,1) |
| Hooded Assassin loses `was_dealt_damage_this_turn` | `an undamaged creature is not a legal target` |
| Engine predicate `turn_history` → live `damage > 0` | `q104_etb_modal_canary_hooded_assassin…` rejects the target: `target must be a creature on the battlefield` |
