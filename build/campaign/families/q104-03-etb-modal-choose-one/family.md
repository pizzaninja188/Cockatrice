# queue-v104 family 03 — ETB choose one

Three creatures whose shared typed entry is the reviewed Downwind Ambusher triggered `choose one`
shape, each with two shipped single-effect payloads.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-etb-modal-choose-one |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Queue | `build/campaign/queue-v104/` |
| Batch gate | **`verify-ce28bfcd-6acb-48f4-a482-e7e91186a436` PASS (exit 0)** on the frozen r3 tree, covering 01-pump-riders, 02-discard-additional and 03-etb-modal-choose-one (one consolidated gate for the batch, 11 cards); commit `a6f19d7e9`; remote `a6f19d7e99dbcf9c82841b50ff58f4edefaf75d0` |
| Status | **verified** — round-1 review fixes applied, round-2 delta review, batch gate exit 0, pushed |

## Cards

| Card | Oracle ID | Cost | Type | Body | Mode 1 | Mode 2 |
|---|---|---|---|---|---|---|
| Tormentor Exarch | `ebc52f9a-ba0c-48ed-bb04-ed086efeb060` | `{3}{R}` | Creature — Phyrexian Cleric | 2/2 | Target creature gets +2/+0 | Target creature gets -0/-2 |
| Defiant Ogre | `db849660-1ad4-4af4-8822-40ba6c0b6d73` | `{5}{R}` | Creature — Ogre Warrior | 3/5 | Put a +1/+1 counter on this creature | Destroy target artifact |
| Hooded Assassin | `a3f76c99-b608-425e-83ca-675acb7c2693` | `{2}{B}` | Creature — Human Assassin | 1/2 | Put a +1/+1 counter on this creature | Destroy target creature that was dealt damage this turn |

## Exact Oracle text (pinned bulk)

- Tormentor Exarch — `When this creature enters, choose one —` / `• Target creature gets +2/+0 until end of turn.` / `• Target creature gets -0/-2 until end of turn.`
- Defiant Ogre — `When this creature enters, choose one —` / `• Put a +1/+1 counter on this creature.` / `• Destroy target artifact.`
- Hooded Assassin — `When this creature enters, choose one —` / `• Put a +1/+1 counter on this creature.` / `• Destroy target creature that was dealt damage this turn.`

All three are Commander-legal, normal-layout, single-face, uniquely named in both pins, identical on
the `prepare.py` identity tuple in both pins, present in
`build/campaign/source/cards-validation.xml`, absent from the live registry, review maps and
`partial-cards.tsv` at admission, unchecked in `CARDS.md` at admission (the refresh flips all three
to `[x]`), and absent from `blocked.tsv` and `queue-exclusions.txt`. See `revalidation.tsv`.

## The stable typed shape

One `triggered_abilities` entry with `trigger: WhenSelfEntersBattlefield` and
`modal: Some((min_modes: 1, max_modes: 1, modes: [..]))`, the reviewed Downwind Ambusher /
Qutrub Forayer shape. Each mode owns one legacy `effects` list and its own targeting group when the
printed mode takes a target.

## Copy from / differences / reused evidence / distinguishing tests / gaps

| Card | Copy from | Differences | Distinguishing tests |
|---|---|---|---|
| Tormentor Exarch | Downwind Ambusher modal trigger; Subtle Strike / Karai's Technique pumps | Both modes are targeted pumps with different deltas | `q104_etb_modal_canary_tormentor_exarch_pumps_a_creature_by_the_printed_amount`, `q104_etb_modal_tormentor_exarch_shrink_mode_matches_the_printed_exchange` |
| Defiant Ogre | Downwind Ambusher modal trigger; Trufflesnout self counter; Drill Too Deep artifact destroy | Mode 1 is untargeted, mode 2 is targeted | `q104_etb_modal_target_only_modes_are_not_selectable_without_a_legal_target`, `q104_etb_modal_defiant_ogre_second_mode_is_legal_when_an_artifact_exists` |
| Hooded Assassin | Downwind Ambusher modal trigger (including its exact damaged filter); Trufflesnout self counter | The second mode's turn-scoped predicate | `q104_etb_modal_canary_hooded_assassin_destroys_a_creature_damaged_this_turn`, `q104_etb_modal_hooded_assassin_rejects_an_undamaged_creature` |

Reused evidence: the Issue #176 disjunctive-filter review that already executes Downwind Ambusher's
positive damage-history mode, the Trufflesnout/Downwind modal shape, and the Drill Too Deep artifact
destroy. Each new card still executes its own actual-card scenario.

Gaps: none. No new typed contract and no engine, protobuf, relay or client file changed. The
history-vs-tally distinction is proven directly by mutating the engine predicate; see "Intended red,
then green".

## Rulings

Two pinned 2014-11-24 rulings apply to Defiant Ogre and Hooded Assassin, plus the Hooded Assassin
regeneration note:

1. *"You choose which mode you're using as you put the ability on the stack ... Once you've chosen a
   mode, you can't change that mode even if the creature leaves the battlefield in response."* —
   `q104_etb_modal_the_mode_choice_is_fixed_once_the_trigger_is_on_the_stack` rejects a replacement
   selection and requires the first choice to resolve.
2. *"If a mode requires a target and there are no legal targets available, that mode can't be chosen.
   You must choose another mode if able."* — `q104_etb_modal_target_only_modes_are_not_selectable_without_a_legal_target`
   asserts the published offer marks the target mode unselectable with no legal target, rejects its
   selection, and resolves the counter mode.
3. **Hooded Assassin only:** *"If a creature was dealt damage but regenerated (which removes all
   damage from it), it will still be a legal target for the second mode."* — EXERCISED by
   `q104_etb_modal_canary_hooded_assassin_destroys_a_creature_damaged_this_turn`, which deals exactly
   lethal damage (Flame Slash for 4) to a 4/4 holding a regeneration shield, asserts the shield is
   spent and the marked damage is 0, asserts the turn-history record survives, and then requires the
   destroy mode to accept and destroy that zero-damage creature. Swapping the engine predicate for a
   live `damage > 0` tally makes the test fail with `target must be a creature on the battlefield`
   (see the mutation table). `q104_etb_modal_hooded_assassin_rejects_an_undamaged_creature` also
   asserts an undamaged bystander is rejected.

Tormentor Exarch has no pinned ruling; its printed text is the governing source.

## Canaries and ordering

- Simplest: **Tormentor Exarch** (two modes, both single-target pumps, exact deltas observable).
- Hardest: **Hooded Assassin** (a turn-scoped predicate that a live damage tally would get wrong).

## Intended red, then green

The family-03 scenarios were red first (`MissingCard` for the three cards), then green after the three
RON files landed. After green, these probes were applied one at a time, observed failing for the
intended reason, and restored byte-identically (md5 compared):

| Probe | Observed red |
|---|---|
| Hooded Assassin: remove `was_dealt_damage_this_turn: Some(true)` | the RON still compiles, but the registry test that pins the predicate fails; the negative-target scenario also loses its guard |
| Engine: replace the history predicate in `characteristics.rs` with a live `damage > 0` tally | `q104_etb_modal_canary_hooded_assassin_destroys_a_creature_damaged_this_turn` fails to choose the mode: `Illegal("target must be a creature on the battlefield")`, proving the canary observes history rather than the tally |
| Tormentor Exarch: `PumpTarget(power: 2, toughness: 0) → (3, 0)` | `q104_etb_modal_canary_tormentor_exarch_pumps_a_creature_by_the_printed_amount` fails at the exact `(4,2)` body assertion |

The engine source is restored and `git diff` on `tricerules-core/src/` is empty.

## Tests

- `tricerules-core/tests/scenario/q104_batch_c.rs` — **10 actual-card scenarios**.
- `tricerules-cards/tests/q104_batch_bc.rs` — the shared ETB-modal registry tests (five of the file's
  ten `#[test]` functions), run in `mechanic_registry`.
- Focused run: `cargo test -p tricerules-core --test scenario q104_etb_modal` (10 tests) and
  `cargo test -p tricerules-cards --test mechanic_registry q104` (18 tests), both green.

Scenario coverage: both canaries, the printed modal shape and line mapping, the unselectable
target-only mode and its live mirror, the undamaged-target rejection, the asymmetric shrink, the fixed
mode choice on all three cards (the cross-card test plus the per-card replacement test for Defiant
Ogre and Hooded Assassin), the printed mana cost, and the rejected second mode choice.

## Presentation

- Tormentor Exarch line 1 → `triggered_abilities/0`, line 2 → `modal/modes/0`, line 3 → `modal/modes/1`;
- Defiant Ogre and Hooded Assassin the same three-line shape.

All three maps resolve every `typed_paths` entry, and the batch re-runs `check-card-evidence.ps1`
on the final frozen bytes before the gate.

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
