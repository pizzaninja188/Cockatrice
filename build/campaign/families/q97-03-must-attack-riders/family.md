# queue-v97 family 03 — "attacks each combat if able" with one printed rider

Three creatures whose whole non-keyword text is CR 508.1d's attack requirement, each with a
different printed rider.

## Delivery summary

| Item | Value |
|---|---|
| Family | 03-must-attack-riders |
| Cards | 3 |
| Band | multi-clause composition (3–5) |
| Status | frozen for independent review, then the batch gate |
| Queue | `build/campaign/queue-v97/` |

## Cards

| Card | Oracle ID | Cost | Body | Rider |
|---|---|---|---|---|
| Monstrous Carabid | `2e29025e-6954-4fbd-933f-81c2309c704e` | `{3}{B}{R}` | 4/4 | Cycling `{B/R}` |
| Mage-Ring Bully | `a0b4fa95-4c61-40ff-b645-a1dbe8825750` | `{1}{R}` | 2/2 | Prowess |
| Insatiable Gorgers | `e4534f33-8784-40a5-af1a-0f9975741aa2` | `{2}{R}{R}` | 5/3 | Madness `{3}{R}` |

## Source and rulings

Exact pinned source JSON under
`build/campaign/queue-v97/families/03-must-attack-riders/source/`, joined by Oracle ID. Pinned
rulings: 1 / 4 / 10 comments respectively, **15 in total**. Two of them (Mage-Ring Bully 2015-06-22
ruling 1 and Insatiable Gorgers 2016-07-13 ruling 1) name the attack-requirement carve-outs, so the
printed characteristic carries that clause and CR 508.1d is the authority. Every comment is cited in
its RON header with the CR clause that carries it and its disposition: EXERCISED, NOT EXERCISED (with
the reason), or N/A.

## The characteristic

`CardFace::must_attack_if_able` is a dedicated data field, not a `StaticAbilityDef` variant
(`tricerules-card-model/src/card_def.rs:720`). Valley Dasher, Ashen Monstrosity and Juggernaut ship
it; the q94 cohort and `attack_each_combat_batch` already assert the CR 508.1d behaviour for five
shipped cards.

## The riders, and why each is already typed

| Rider | Typed destination | Shipped analogue |
|---|---|---|
| Cycling `{B/R}` | hand-zone `activated_abilities` with `Mana` + `DiscardSelf` + `Draw(1)` | Lurching Rotbeast, Jungle Weaver, Savai Triome |
| Prowess | `TriggerCondition::WheneverPlayerCastsSpell { filter: Noncreature }` + `PumpTarget(subject: Source)` | Lightning Visionary; `prowess_batch`, `prowess_creatures_batch`, `q92_batch_a`, `issue_248_prowess` |
| Madness `{3}{R}` | `StaticAbilityDef::Madness { cost }` | Arrogant Wurm, Fiery Temper, Obsessive Search |

Prowess is *not* a `Keyword` variant in this model, which is why Mage-Ring Bully carries a triggered
ability rather than a keyword list entry. Madness is a **static** replacement, not a trigger.

## The one genuinely new composition

Monstrous Carabid is the first shipped card to combine a **hybrid mana symbol with `DiscardSelf`** in
an activated cost. Both leaves are independently shipped: hybrid printed and activation costs on
Boros Recruit, Ashenmoor Gouger and Cabaretti Initiate; `DiscardSelf` in 178 shipped card files.
The cost parser is the same `ManaCost` path, and the test proves both halves of the symbol are
independently payable.

That is a composition, not a new contract: no new typed field, no new enum variant, no new engine
branch. It is recorded here because it is the only place in the three families where two shipped
leaves meet for the first time.

## Differences from the analogues

No new primitive and no new parameter value. The bodies, costs and rider parameters differ from the
shipped analogues within the same leaves.

## Test evidence

`tricerules-core/tests/scenario/q97_batch_c.rs` — 9 tests:

| Test | What it proves |
|---|---|
| `..._canary_simplest_mage_ring_bully_must_attack_and_keeps_prowess` | canary: printed body, the loaded requirement, an empty declaration rejected, the legal declaration accepted |
| `..._canary_hardest_monstrous_carabid_keeps_its_hybrid_cycling` | canary: cycling from hand consumes exactly its printed symbol, draws exactly one, discards itself |
| `..._monstrous_carabid_cycling_accepts_either_hybrid_half` | one leg pays black, one pays red: an implementation that hard-coded a half fails the other leg |
| `..._every_member_applies_the_printed_requirement` | all three: printed body, loaded requirement, empty declaration rejected, legal declaration accepted |
| `..._is_skippable_while_summoning_sick` | CR 302.6: the requirement does not apply while summoning sick, so "if able" is real and not "always attacks" |
| `..._is_skippable_while_tapped` | the pinned ruling's "is tapped" carve-out: a distinct reason from summoning sickness, so "always attacks" fails here even if the sickness leg passes |
| `..._mage_ring_bully_prowess_pumps_only_on_a_noncreature_cast` | a creature spell does **not** pump; a noncreature spell pumps exactly +1/+1, and the creature is provably unpumped before the trigger resolves and pumped after the trigger resolves while the spell is still on the stack (CR 702.108a ordering) |
| `..._insatiable_gorgers_madness_exiles_the_discarded_card` | the discarded card is exiled, not binned; the printed `{3}{R}` madness cost is paid exactly; the creature arrives as a printed 5/3 |
| `..._leaves_opponent_zones_and_life_untouched` | privacy and scope |

`tricerules-cards/tests/q97_batch_b.rs` — 1 registry test for the three cards: identity, body, the
`must_attack_if_able` flag, and each rider asserted at its own typed path — the hand-zone activation
with its exact printed cost and draw effect, the prowess trigger with its `caster: Controller` and
`card_type: Noncreature` filter (asserted field by field, not merely that a cast trigger exists) and
its +1/+1 source pump, and the madness static with its printed cost.

## Mutation evidence

Two mutations were run and reverted:

1. Changing Insatiable Gorgers' madness cost from `{3}{R}` to `{1}{R}` fails the madness scenario on
   the exact-pool assertion. **The first version of that test passed this mutation**, which is why
   the scenario was rewritten to actually cast the card for its madness cost rather than only
   observing the exile.
2. Changing Mage-Ring Bully's prowess filter from `Some(Noncreature)` to the unfiltered default fails
   the registry test on the filter assertion, so the "triggers only on noncreature" clause is real
   evidence at both the data and the behavioural level.
3. The "first shipped hybrid + `DiscardSelf`" claim was verified by scanning all 6112 card RONs:
   `monstrous_carabid` is the only file containing both in code. That is a corpus scan, not a
   mutation.

## Round-2 correction note

Round 2 caught a misquoted ruling (`Faerie Tauntings`, not `Faerie Trickery`), a stale review-map
`covers` string, a ruling marked NOT EXERCISED that the scenario actually does exercise, and two
rulings marked N/A that shipped tests already cover. All are corrected in round 3, and the prowess
ordering claim is now backed by asserting the creature is unpumped before the trigger resolves and
pumped after it resolves with the spell still on the stack. A stripped-comment diff of all three RONs
against `snapshot-r1.tar` shows no body change.

## Scope boundary

No shared test, no shared helper and no engine file changed. The two registration files gain one
module line each.
